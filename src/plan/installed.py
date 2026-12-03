import importlib.metadata
import json
import sys


versions = {}
for name in sys.argv[1:]:
    try:
        versions[name] = importlib.metadata.version(name)
    except importlib.metadata.PackageNotFoundError:
        pass

print(json.dumps({"schema": "upgrade-anything/installed-python@1", "versions": versions}, sort_keys=True))
