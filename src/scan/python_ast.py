import ast
import contextlib
import importlib
import importlib.machinery
import importlib.metadata
import importlib.util
import os
import sys

root, distribution, target = sys.argv[1:]
root = os.path.abspath(root)
normalized = distribution.lower().replace("_", "-").replace(".", "-")
detected = None
top_levels = set()


def recorded_top_levels(metadata):
    names = set()
    suffixes = tuple(importlib.machinery.all_suffixes())
    for path in metadata.files or ():
        if not str(path).endswith(suffixes):
            continue
        parts = path.parts
        name = parts[0] if len(parts) > 1 else parts[0].split(".")[0]
        if name.isidentifier():
            names.add(name)
    return names


try:
    metadata = importlib.metadata.distribution(distribution)
    detected = metadata.version
    top_level = metadata.read_text("top_level.txt") or ""
    top_levels.update(line.strip() for line in top_level.splitlines() if line.strip())
    if not top_levels:
        top_levels.update(recorded_top_levels(metadata))
except importlib.metadata.PackageNotFoundError:
    pass
if not top_levels:
    top_levels.add(normalized.replace("-", "_"))

target_available = detected == target

uses = []
parse_errors = []


def symbol_available(module, symbol):
    if not target_available:
        return None
    with contextlib.redirect_stdout(sys.stderr):
        # Optional top-level modules must not hide usable modules from the same wheel.
        try:
            importlib.import_module(module.split(".")[0])
        except Exception:
            return None
        try:
            imported = importlib.import_module(module)
            if symbol is None:
                return True
            if symbol == "*":
                return None
            if hasattr(imported, symbol):
                return True
            return importlib.util.find_spec(module + "." + symbol) is not None
        except Exception:
            return False


def add_use(path, line, module, symbol):
    if not any(module == name or module.startswith(name + ".") for name in top_levels):
        return
    uses.append({"file": path, "line": line, "module": module, "symbol": symbol,
                 "available": symbol_available(module, symbol)})

class UsageVisitor(ast.NodeVisitor):
    def __init__(self, path):
        self.path = path
        self.aliases = {}

    def visit_Import(self, node):
        for alias in node.names:
            local = alias.asname or alias.name.split(".")[0]
            actual = alias.name if alias.asname else alias.name.split(".")[0]
            self.aliases[local] = actual
            add_use(self.path, node.lineno, alias.name, None)

    def visit_ImportFrom(self, node):
        if node.level or not node.module:
            return
        for alias in node.names:
            add_use(self.path, node.lineno, node.module, alias.name)

    def visit_Attribute(self, node):
        if isinstance(node.value, ast.Name) and node.value.id in self.aliases:
            module = self.aliases[node.value.id]
            add_use(self.path, node.lineno, module, node.attr)
        self.generic_visit(node)

for directory, subdirectories, files in os.walk(root):
    subdirectories[:] = sorted(name for name in subdirectories if name not in {
        ".git", ".upgrade", ".venv", "venv", "node_modules", "__pycache__", "build", "dist"
    })
    for filename in sorted(files):
        if not filename.endswith(".py"):
            continue
        absolute = os.path.join(directory, filename)
        relative = os.path.relpath(absolute, root).replace(os.sep, "/")
        try:
            with open(absolute, encoding="utf-8") as source:
                tree = ast.parse(source.read(), filename=relative)
        except (OSError, UnicodeError, SyntaxError) as error:
            parse_errors.append(relative + ": " + str(error).splitlines()[0])
            continue
        UsageVisitor(relative).visit(tree)

uses.sort(key=lambda item: (item["file"], item["line"], item["module"], item["symbol"] or ""))
print(__import__("json").dumps({
    "uses": uses,
    "parse_errors": sorted(parse_errors),
    "detected_version": detected,
}))
