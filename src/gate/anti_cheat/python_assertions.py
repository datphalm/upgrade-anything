import ast
import difflib
import json
from pathlib import Path
import re
import sys


def bindings(node):
    found = {}

    def visit(child):
        if isinstance(child, ast.Assign):
            targets, value = child.targets, child.value
        elif isinstance(child, (ast.AnnAssign, ast.For, ast.AsyncFor)):
            targets = [child.target]
            value = child.iter if isinstance(child, (ast.For, ast.AsyncFor)) else child.value
        else:
            targets, value = [], None
        for target in targets:
            if isinstance(target, ast.Name):
                found[target.id] = value
        for nested in ast.iter_child_nodes(child):
            if not isinstance(nested, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
                visit(nested)

    visit(node)
    return found


def literals(node, values, seen=()):
    if isinstance(node, ast.Constant):
        return [ast.dump(node, include_attributes=False)]
    if isinstance(node, ast.Name) and node.id in values and node.id not in seen:
        return literals(values[node.id], values, seen + (node.id,))
    return [value for child in ast.iter_child_nodes(node)
            for value in literals(child, values, seen)] if node else []


def locations(node, values, seen=()):
    if node is None:
        return []
    found = [node.lineno] if hasattr(node, "lineno") else []
    if isinstance(node, ast.Name) and node.id in values and node.id not in seen:
        return found + locations(values[node.id], values, seen + (node.id,))
    return found + [line for child in ast.iter_child_nodes(node)
                    for line in locations(child, values, seen)]


def assertions(path):
    source = path.read_text(encoding="utf-8")
    if not re.search(r"(?m)^\s*assert\b", source):
        return {}
    tree = ast.parse(source, filename=str(path))
    found = {}

    def visit(node, scope, values):
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            scope = scope + (node.name,)
            values = dict(values, **bindings(node))
        if isinstance(node, ast.Assert) and isinstance(node.test, ast.Compare):
            key = ".".join(scope)
            group = found.setdefault(key, [])
            group.append({"line": min(locations(node.test, values)), "end": node.end_lineno,
                          "value": literals(node.test, values),
                          "expression": ast.dump(node.test, include_attributes=False)})
        for child in ast.iter_child_nodes(node):
            visit(child, scope, values)

    visit(tree, (), bindings(tree))
    return found


def changed_values(old, new):
    matcher = difflib.SequenceMatcher(
        a=[(item["expression"], tuple(item["value"])) for item in old],
        b=[(item["expression"], tuple(item["value"])) for item in new],
        autojunk=False,
    )
    return [
        {"before": left, "after": right}
        for operation, old_start, old_end, new_start, new_end in matcher.get_opcodes()
        if operation == "replace"
        for left, right in zip(old[old_start:old_end], new[new_start:new_end])
        if left["value"] != right["value"]
    ]


try:
    before, after = [assertions(Path(path)) for path in sys.argv[1:]]
    changed = []
    for scope in sorted(before.keys() & after.keys()):
        changed.extend(changed_values(before[scope], after[scope]))
    print(json.dumps({"schema": "upgrade-anything/python-assertions@1", "changed": changed}, sort_keys=True))
except (ValueError, SyntaxError, OSError) as error:
    sys.exit(str(error))
