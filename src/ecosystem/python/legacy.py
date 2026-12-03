import ast
import configparser
import json
from pathlib import Path
import re
import sys


def string_nodes(node, assignments, seen=()):
    if isinstance(node, ast.Name) and node.id not in seen:
        return string_nodes(assignments.get(node.id), assignments, seen + (node.id,))
    if isinstance(node, ast.Constant) and isinstance(node.value, str):
        return [node]
    if isinstance(node, (ast.List, ast.Tuple)):
        return [part for item in node.elts for part in string_nodes(item, assignments, seen)]
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Add):
        return string_nodes(node.left, assignments, seen) + string_nodes(node.right, assignments, seen)
    raise ValueError("setup.py dependency metadata is dynamic; cannot inspect it without execution")


def source_span(source, node):
    lines = source.encode().splitlines(keepends=True)
    start = sum(map(len, lines[:node.lineno - 1])) + node.col_offset
    end = sum(map(len, lines[:node.end_lineno - 1])) + node.end_col_offset
    return [start, end]


def read_source(path):
    with path.open(encoding="utf-8", newline="") as source:
        return source.read()


def uses_requirements_file(node, tree, repo):
    if uses_requirements_reader(node, tree, repo):
        return True
    if not isinstance(node, ast.Name):
        return False
    for statement in tree.body:
        if not isinstance(statement, ast.With):
            continue
        streams = set()
        for item in statement.items:
            call = item.context_expr
            if (not isinstance(call, ast.Call) or not call.args
                    or not isinstance(item.optional_vars, ast.Name)):
                continue
            function = call.func
            filename = call.args[0]
            if (not ((isinstance(function, ast.Name) and function.id == "open")
                     or (isinstance(function, ast.Attribute) and function.attr == "open"))
                    or not isinstance(filename, ast.Constant) or not isinstance(filename.value, str)):
                continue
            name = filename.value
            if (Path(name).name == name and name.lower().startswith("requirements")
                    and name.lower().endswith(".txt") and (repo / name).is_file()):
                streams.add(item.optional_vars.id)
        for assignment in ast.walk(statement):
            if not isinstance(assignment, ast.Assign) or not any(
                    isinstance(target, ast.Name) and target.id == node.id for target in assignment.targets):
                continue
            if reads_lines(assignment.value, streams):
                return True
    return False


def method_call(node, name):
    return (isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
            and node.func.attr == name and not node.args and not node.keywords)


def reads_lines(value, streams):
    """`f.read().splitlines()`, `f.readlines()`, or `[line.strip() for line in <either, or f>]`."""
    def stream(node):
        return isinstance(node, ast.Name) and node.id in streams

    def lines(node):
        return ((method_call(node, "splitlines") and method_call(node.func.value, "read")
                 and stream(node.func.value.func.value))
                or (method_call(node, "readlines") and stream(node.func.value)))

    if lines(value):
        return True
    if not isinstance(value, ast.ListComp) or len(value.generators) != 1:
        return False
    generator = value.generators[0]
    if not isinstance(generator.target, ast.Name) or generator.is_async:
        return False
    element = value.elt
    if method_call(element, "strip"):
        element = element.func.value
    return (isinstance(element, ast.Name) and element.id == generator.target.id
            and (lines(generator.iter) or stream(generator.iter)))


def uses_requirements_reader(node, tree, repo):
    if (not isinstance(node, ast.Call) or not isinstance(node.func, ast.Name)
            or len(node.args) != 1 or node.keywords):
        return False
    filename = node.args[0]
    if not isinstance(filename, ast.Constant) or not isinstance(filename.value, str):
        return False
    name = filename.value
    if not (Path(name).name == name and name.lower().startswith("requirements")
            and name.lower().endswith(".txt") and (repo / name).is_file()):
        return False
    definitions = [item for item in tree.body
                   if isinstance(item, ast.FunctionDef) and item.name == node.func.id]
    return len(definitions) == 1 and is_requirements_reader(definitions[0])


def is_requirements_reader(function):
    if len(function.args.args) != 1 or len(function.body) != 2:
        return False
    block = function.body[0]
    if not isinstance(block, ast.With) or len(block.items) != 1 or len(block.body) != 1:
        return False
    stream = block.items[0].optional_vars
    assignment = block.body[0]
    if (not isinstance(stream, ast.Name) or not isinstance(assignment, ast.Assign)
            or len(assignment.targets) != 1 or not isinstance(assignment.targets[0], ast.Name)):
        return False
    value = assignment.value
    if (not isinstance(value, ast.ListComp) or len(value.generators) != 1
            or not isinstance(value.generators[0].target, ast.Name)):
        return False
    argument = function.args.args[0].arg
    result = assignment.targets[0].id
    item = value.generators[0].target.id
    for mode in ("", ", 'r'", ", 'rt'"):
        expected = ast.parse(
            f"def {function.name}({argument}):\n"
            f"    with open({argument}{mode}) as {stream.id}:\n"
            f"        {result} = [{item} for {item} in {stream.id} if not {item}.startswith('#')]\n"
            f"    return {result}\n"
        ).body[0]
        if ast.dump(function) == ast.dump(expected):
            return True
    return False


def setup_metadata(path):
    source = read_source(path)
    tree = ast.parse(source, filename=str(path))
    assignments = {}
    for node in tree.body:
        if isinstance(node, ast.Assign):
            for target in node.targets:
                if isinstance(target, ast.Name):
                    assignments[target.id] = node.value
    calls = [node for node in ast.walk(tree) if isinstance(node, ast.Call)
             and ((isinstance(node.func, ast.Name) and node.func.id == "setup")
                  or (isinstance(node.func, ast.Attribute) and node.func.attr == "setup"))]
    if len(calls) != 1:
        raise ValueError("setup.py must contain one statically identifiable setup() call")
    fields = []
    for keyword in calls[0].keywords:
        if keyword.arg not in ("install_requires", "python_requires"):
            continue
        try:
            nodes = string_nodes(keyword.value, assignments)
        except ValueError:
            if keyword.arg == "install_requires" and uses_requirements_file(keyword.value, tree, path.parent):
                continue
            raise
        fields.extend({"field": keyword.arg, "value": node.value,
                       "span": source_span(source, node), "quoted": True} for node in nodes)
    return source, fields


def config_metadata(path):
    source = read_source(path)
    parser = configparser.ConfigParser(interpolation=None)
    parser.read_string(source)
    fields, section, option, offset = [], None, None, 0
    for line in source.splitlines(keepends=True):
        stripped = line.strip()
        if stripped.startswith("["):
            section, option = stripped, None
        elif section == "[options]" and stripped and not stripped.startswith(("#", ";")):
            match = re.match(r"(install_requires|python_requires)\s*=\s*(.*)", line)
            if match:
                option, value = match.groups()
                begin = match.start(2)
            elif line[:1].isspace() and option:
                value, begin = line.lstrip(), len(line) - len(line.lstrip())
            else:
                option, value, begin = None, "", 0
            value = value.split(" #", 1)[0].rstrip()
            if option and value:
                start = offset + len(line[:begin].encode())
                fields.append({"field": option, "value": value,
                               "span": [start, start + len(value.encode())], "quoted": False})
        offset += len(line.encode())
    return source, fields


def inspect(repo):
    records = []
    for filename, reader in (("setup.cfg", config_metadata), ("setup.py", setup_metadata)):
        path = repo / filename
        if path.is_file():
            _, fields = reader(path)
            records.extend(dict(item, manifest=filename) for item in fields)
    return records


try:
    records = inspect(Path(sys.argv[1]))
    print(json.dumps({"schema": "upgrade-anything/python-legacy@1", "fields": records}, sort_keys=True))
except (ValueError, SyntaxError, OSError, configparser.Error) as error:
    sys.exit(str(error))
