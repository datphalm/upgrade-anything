import atexit
import contextlib
import dis
import inspect
import json
import math
import os
import sys
import time


MAX_BYTES = 5 * 1024 * 1024
MAX_VALUE_BYTES = 64 * 1024
MAX_DEPTH = 8
MAX_ITEMS = 256
MAX_STRING = 8192
MAX_INTEGER_BITS = 4096
# Enough examples per function to catch drift, without slowing hot helpers or filling the cap.
MAX_CALLS_PER_FUNCTION = 50
MISSING = object()


def sensitive(name):
    lowered = name.lower()
    return any(word in lowered for word in ("key", "token", "secret", "password"))


@contextlib.contextmanager
def file_lock(output):
    lock_path = output + ".lock"
    stream = open(lock_path, "a+b")
    if os.name == "nt":
        import msvcrt
        stream.seek(0)
        if os.path.getsize(lock_path) == 0:
            stream.write(b"0")
            stream.flush()
        stream.seek(0)
        while True:
            try:
                msvcrt.locking(stream.fileno(), msvcrt.LK_NBLCK, 1)
                break
            except OSError:
                time.sleep(0.05)
    else:
        import fcntl
        fcntl.flock(stream.fileno(), fcntl.LOCK_EX)
    try:
        yield
    finally:
        if os.name == "nt":
            stream.seek(0)
            msvcrt.locking(stream.fileno(), msvcrt.LK_UNLCK, 1)
        else:
            fcntl.flock(stream.fileno(), fcntl.LOCK_UN)
        stream.close()


def safe(value, depth=0):
    kind = type(value)
    if value is None or kind is bool:
        return value
    if kind is int:
        return value if value.bit_length() <= MAX_INTEGER_BITS else MISSING
    if kind is str:
        return value if len(value) <= MAX_STRING else MISSING
    if kind is float:
        return value if math.isfinite(value) else MISSING
    if depth >= MAX_DEPTH:
        return MISSING
    if kind in (list, tuple):
        if len(value) > MAX_ITEMS:
            return MISSING
        converted = [safe(item, depth + 1) for item in value]
        return MISSING if MISSING in converted else converted
    if kind is dict:
        if len(value) > MAX_ITEMS:
            return MISSING
        converted = {}
        for name, item in value.items():
            if type(name) is not str:
                return MISSING
            if sensitive(name):
                continue
            item = safe(item, depth + 1)
            if item is MISSING:
                return MISSING
            converted[name] = item
        return converted
    return MISSING


def contains_sensitive_key(value, depth=0):
    if depth >= MAX_DEPTH:
        return True
    if type(value) is dict:
        if len(value) > MAX_ITEMS:
            return True
        return any(
            type(name) is not str or sensitive(name) or contains_sensitive_key(item, depth + 1)
            for name, item in value.items()
        )
    if type(value) in (list, tuple):
        return len(value) > MAX_ITEMS or any(contains_sensitive_key(item, depth + 1) for item in value)
    return False


def inside_repository(root, filename):
    if filename.startswith("<") and filename.endswith(">"):
        return None
    resolved = os.path.realpath(filename)
    try:
        relative = os.path.relpath(resolved, root)
    except ValueError:
        return None
    if relative == os.pardir or relative.startswith(os.pardir + os.sep):
        return None
    parts = relative.split(os.sep)
    if any(part in ("tests", "test", "__pycache__", ".upgrade", ".venv", "node_modules") for part in parts):
        return None
    basename = parts[-1]
    if basename.lower().startswith("test") and basename.lower().endswith(".py"):
        return None
    if basename.lower().endswith("_test.py"):
        return None
    return relative.replace(os.sep, "/")


def parameter_names(code):
    names = list(code.co_varnames[:code.co_argcount + code.co_kwonlyargcount])
    offset = len(names)
    varargs = None
    varkw = None
    if code.co_flags & inspect.CO_VARARGS:
        varargs = code.co_varnames[offset]
        names.append(varargs)
        offset += 1
    if code.co_flags & inspect.CO_VARKEYWORDS:
        varkw = code.co_varnames[offset]
        names.append(varkw)
    return names, varargs, varkw


def arguments_for(frame):
    code = frame.f_code
    names, varargs, varkw = parameter_names(code)
    arguments = {}
    for name in names:
        if sensitive(name):
            return None
        raw = frame.f_locals.get(name, MISSING)
        if contains_sensitive_key(raw):
            return None
        value = safe(raw)
        if value is MISSING:
            return None
        arguments[name] = value
    return {
        "values": arguments,
        "positional": list(code.co_varnames[:code.co_argcount]),
        "positional_only": list(code.co_varnames[:code.co_posonlyargcount]),
        "varargs": varargs,
        "varkw": varkw,
    }


def callable_name(frame):
    name = frame.f_code.co_name
    qualified = getattr(frame.f_code, "co_qualname", name)
    if name.startswith(("_", "<")) or "<locals>" in qualified:
        return None
    function = frame.f_globals.get(qualified.split(".")[0])
    for part in qualified.split(".")[1:]:
        function = getattr(function, part, None)
    if getattr(function, "__code__", None) is not frame.f_code:
        return None
    suspended = inspect.CO_GENERATOR | inspect.CO_COROUTINE | inspect.CO_ASYNC_GENERATOR
    return None if frame.f_code.co_flags & suspended else qualified


class Recorder:
    def __init__(self, root, output):
        self.root = os.path.realpath(root)
        self.output = output
        self.pending = {}
        self.paths = {}
        self.targets = {}
        self.counts = {}
        self.seen = set()
        self.truncated = False
        self.active = True

    def append(self, code, record):
        if not self.active:
            return
        line = (json.dumps(record, separators=(",", ":"), allow_nan=False) + "\n").encode("utf-8")
        if line in self.seen:
            return
        with file_lock(self.output):
            current_size = os.path.getsize(self.output)
            if len(line) > MAX_VALUE_BYTES or current_size + len(line) > MAX_BYTES:
                self.active = False
                self.truncated = True
                return
            with open(self.output, "ab") as stream:
                stream.write(line)
        self.seen.add(line)
        self.counts[code] = self.counts.get(code, 0) + 1

    def target(self, frame):
        """Where a code object lives and what it is called, worked out once per code object."""
        code = frame.f_code
        try:
            return self.targets[code]
        except KeyError:
            pass
        filename = code.co_filename
        if filename not in self.paths:
            self.paths[filename] = inside_repository(self.root, filename)
        relative = self.paths[filename]
        found = None
        if relative is not None:
            qualified = callable_name(frame)
            module = frame.f_globals.get("__name__")
            if qualified is not None and module and module != "__main__":
                found = (module, qualified, relative)
        self.targets[code] = found
        return found

    def wanted(self, code):
        return self.active and self.targets.get(code) is not None and self.counts.get(code, 0) < MAX_CALLS_PER_FUNCTION

    def capture(self, frame):
        """Remember a call's arguments; False means this code object never needs watching again."""
        found = self.target(frame)
        if found is None or not self.wanted(frame.f_code):
            return False
        if sensitive(found[1]):
            # The result of `load_api_key()` or `Token.issue()` is the secret itself.
            return False
        captured = arguments_for(frame)
        if captured is not None:
            self.pending[id(frame)] = (found, captured)
        return True

    def returned(self, frame, value):
        captured = self.pending.pop(id(frame), None)
        if captured is None:
            return
        result = safe(value)
        if result is MISSING:
            return
        (module, qualified, relative), arguments = captured
        self.append(frame.f_code, {
            "function": module + ":" + qualified,
            "module": module,
            "qualified": qualified,
            "path": relative,
            "arguments": arguments,
            "result": result,
        })

    def profile(self, frame, event, value):
        if not self.active:
            sys.setprofile(None)
            return
        if event == "call":
            self.capture(frame)
        elif event == "return":
            if dis.opname[frame.f_code.co_code[frame.f_lasti]] in ("RETURN_VALUE", "RETURN_CONST"):
                self.returned(frame, value)
            else:
                self.pending.pop(id(frame), None)

    def finish(self):
        directory = os.path.dirname(self.output)
        temporary = os.path.join(directory, "metadata.json.tmp")
        with file_lock(self.output):
            try:
                with open(os.path.join(directory, "metadata.json"), encoding="utf-8") as stream:
                    previous = json.load(stream)
            except (OSError, ValueError):
                previous = {}
            with open(self.output, "rb") as stream:
                recorded = sum(1 for line in stream if line.strip())
            metadata = {
                "schema": "upgrade-anything/calls@1",
                "available": True,
                "recorded": recorded,
                "truncated": self.truncated or previous.get("truncated", False),
            }
            with open(temporary, "w", encoding="utf-8") as stream:
                json.dump(metadata, stream, sort_keys=True)
            os.replace(temporary, os.path.join(directory, "metadata.json"))
            # Django code only runs after django.setup(); replay needs the settings the tests used.
            settings = os.environ.get("DJANGO_SETTINGS_MODULE")
            context = os.path.join(directory, "context.json")
            if settings and "django" in sys.modules and not os.path.exists(context):
                with open(context, "w", encoding="utf-8") as stream:
                    json.dump({"django_settings_module": settings}, stream, sort_keys=True)

    def monitor(self):
        """Python 3.12+: watch only function starts and returns, and switch off every code object
        outside the repository after its first call, so library and test code run at full speed."""
        monitoring = sys.monitoring
        tool = monitoring.PROFILER_ID
        monitoring.use_tool_id(tool, "upgrade-anything")
        disable = monitoring.DISABLE

        def started(code, _offset):
            return None if self.capture(sys._getframe(1)) else disable

        def finished(code, _offset, value):
            self.returned(sys._getframe(1), value)
            return None if self.wanted(code) or self.pending else disable

        def unwound(code, _offset, _exception):
            self.pending.pop(id(sys._getframe(1)), None)

        events = monitoring.events
        monitoring.register_callback(tool, events.PY_START, started)
        monitoring.register_callback(tool, events.PY_RETURN, finished)
        monitoring.register_callback(tool, events.PY_UNWIND, unwound)
        monitoring.set_events(tool, events.PY_START | events.PY_RETURN | events.PY_UNWIND)

    def start(self):
        atexit.register(self.finish)
        if hasattr(sys, "monitoring"):
            try:
                self.monitor()
                return
            except ValueError:
                pass  # another profiler holds the tool id; fall back to the profile hook
        sys.setprofile(self.profile)
        try:
            import threading
            threading.setprofile(self.profile)
        except Exception:
            pass


def start():
    root = os.environ.get("UPGRADE_ANYTHING_CALLS_ROOT")
    output = os.environ.get("UPGRADE_ANYTHING_CALLS_FILE")
    if root and output:
        Recorder(root, output).start()


start()
