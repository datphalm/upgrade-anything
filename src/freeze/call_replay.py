import contextlib
import importlib
import importlib.util
import inspect
import json
import math
import os
import sys

MAX_DEPTH = 8
MAX_ITEMS = 256
MAX_STRING = 8192
MAX_INTEGER_BITS = 4096


def sensitive(name):
    lowered = name.lower()
    return any(word in lowered for word in ("key", "token", "secret", "password"))


def json_safe(value, depth=0):
    kind = type(value)
    if value is None or kind is bool:
        return value
    if kind is int and value.bit_length() <= MAX_INTEGER_BITS:
        return value
    if kind is str and len(value) <= MAX_STRING:
        return value
    if kind is float and math.isfinite(value):
        return value
    if depth >= MAX_DEPTH:
        raise TypeError("return value is not JSON-safe")
    if kind in (list, tuple) and len(value) <= MAX_ITEMS:
        return [json_safe(item, depth + 1) for item in value]
    if kind is dict and len(value) <= MAX_ITEMS:
        converted = {}
        for name, item in value.items():
            if type(name) is not str:
                raise TypeError("return value is not JSON-safe")
            if not sensitive(name):
                converted[name] = json_safe(item, depth + 1)
        return converted
    raise TypeError("return value is not JSON-safe")


def load_module(name):
    spec = importlib.util.find_spec(name)
    if spec is None or spec.loader is None or not hasattr(spec.loader, "get_source"):
        module = importlib.import_module(name)
    else:
        source = spec.loader.get_source(name)
        if source is None:
            module = importlib.import_module(name)
        else:
            module = importlib.util.module_from_spec(spec)
            sys.modules[name] = module
            try:
                exec(compile(source, spec.origin, "exec"), module.__dict__)
            except Exception:
                sys.modules.pop(name, None)
                raise
    return module


def invoke(function, encoded):
    values = encoded["values"]
    signature = inspect.signature(function)
    positional = []
    keyword = {}
    varargs_name = encoded.get("varargs")
    varkw_name = encoded.get("varkw")
    varargs = values.get(varargs_name, []) if varargs_name else []
    extra = values.get(varkw_name, {}) if varkw_name else {}
    for parameter in signature.parameters.values():
        if parameter.kind == inspect.Parameter.VAR_POSITIONAL:
            positional.extend(varargs)
        elif parameter.kind == inspect.Parameter.VAR_KEYWORD:
            keyword.update(extra)
        elif parameter.name in values:
            if parameter.kind == inspect.Parameter.POSITIONAL_ONLY:
                positional.append(values[parameter.name])
            elif parameter.kind == inspect.Parameter.POSITIONAL_OR_KEYWORD and varargs_name:
                positional.append(values[parameter.name])
            else:
                keyword[parameter.name] = values[parameter.name]
        elif parameter.default is inspect.Parameter.empty:
            raise TypeError("required parameter was not recorded: " + parameter.name)
    return function(*positional, **keyword)


RENDERED_VALUE = 120
RENDERED_ARGUMENT = 60


def render(value, limit):
    """A short, readable JSON rendering of a recorded value for reports."""
    text = json.dumps(value, ensure_ascii=False, sort_keys=True, allow_nan=False)
    return text if len(text) <= limit else text[: limit - 1] + "…"


def render_arguments(encoded):
    """The recorded arguments as `name=value, ...` in signature order."""
    return ", ".join(
        name + "=" + render(value, RENDERED_ARGUMENT) for name, value in encoded["values"].items()
    )


class Replayer:
    def __init__(self):
        self.modules = {}
        self.failed = {}

    def resolve(self, module_name, qualified_name):
        if module_name in self.failed:
            raise self.failed[module_name]
        if module_name not in self.modules:
            try:
                self.modules[module_name] = load_module(module_name)
            except (Exception, SystemExit) as error:
                # A module that exits or fails on import (missing test settings) fails every call in it.
                self.failed[module_name] = error
                raise
        value = self.modules[module_name]
        for part in qualified_name.split("."):
            value = getattr(value, part)
        return value

    def replay(self, record):
        label = record["function"]
        try:
            with contextlib.redirect_stdout(sys.stderr):
                function = self.resolve(record["module"], record["qualified"])
                actual = json_safe(invoke(function, record["arguments"]))
            encoded = json.dumps(actual, sort_keys=True, separators=(",", ":"), allow_nan=False)
            expected = json.dumps(record["result"], sort_keys=True, separators=(",", ":"), allow_nan=False)
            if encoded == expected:
                return {"function": label, "passed": True, "detail": ""}
            return {
                "function": label,
                "passed": False,
                "detail": "return value changed",
                "arguments": render_arguments(record["arguments"]),
                "expected": render(record["result"], RENDERED_VALUE),
                "actual": render(actual, RENDERED_VALUE),
            }
        except (Exception, SystemExit) as error:
            return {"function": label, "passed": False, "detail": type(error).__name__}


def prepare_context(calls_path):
    """Set up the framework context the tests ran under, as far as the recording knows it."""
    try:
        with open(os.path.join(os.path.dirname(calls_path), "context.json"), encoding="utf-8") as stream:
            context = json.load(stream)
    except (OSError, ValueError):
        return
    settings = context.get("django_settings_module")
    if settings:
        os.environ.setdefault("DJANGO_SETTINGS_MODULE", settings)
        try:
            with contextlib.redirect_stdout(sys.stderr):
                import django
                django.setup()
        except Exception:
            pass  # calls that need Django then fail on both versions and count as coverage gaps


def main():
    root, calls_path = sys.argv[1:3]
    sys.path.insert(0, root)
    prepare_context(calls_path)
    with open(calls_path, encoding="utf-8") as stream:
        records = [json.loads(line) for line in stream if line.strip()]
    replayer = Replayer()
    results = [replayer.replay(record) for record in records]
    print(json.dumps({"schema": "upgrade-anything/call-replay@1", "results": results}, sort_keys=True))


if __name__ == "__main__":
    main()
