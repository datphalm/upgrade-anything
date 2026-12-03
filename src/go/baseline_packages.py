"""Print the baseline environment's registry packages as `name==version` requirements.

Skips the packages named on the command line (the one being upgraded), pip itself, and
anything installed from a directory, URL or VCS checkout (the project's own editable install).
"""
import importlib.metadata
import json
import re
import sys


def normalized(name):
    return re.sub(r"[-_.]+", "-", name).lower()


skipped = {normalized(name) for name in sys.argv[1:]} | {"pip"}
requirements = {}
for distribution in importlib.metadata.distributions():
    name = distribution.metadata["Name"]
    if not name or normalized(name) in skipped or distribution.read_text("direct_url.json"):
        continue
    requirements[normalized(name)] = f"{name}=={distribution.version}"

print(json.dumps(sorted(requirements.values())))
