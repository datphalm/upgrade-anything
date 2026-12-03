# Upgrade task

Rung: pydantic@2 (1.10.27 to 2.12.5)

Changelog URL: https://pydantic.dev/docs/validation/latest/get-started/changelog/

Relevant release notes:
Release notes: available
Version range: (1.10.27, 2.12.5]

- [2.0.2](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > - Docs: Fixed constr documentation, renamed old regex to new pattern, #6452 by @miili

- [2.4.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Changes
  > - Mark Extra as deprecated by @disrupted in #7299

- [2.5.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / New Features
  > - CallableDiscriminator renamed to Discriminator by @dmontagu in #8047

- [2.6.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Fix issue unittest.mock deprecation warnings  by @ibleedicare in #8262

- [2.6.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Fix type annotation of ModelMetaclass.__prepare__ by @slanzmich in #8305

- [2.6.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Fix usage of @deprecated by @Viicos in #8294

- [2.6.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Move getattr warning in deprecated BaseConfig by @tlambert03 in #7183

- [2.7.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Changes
  > - Breaking Change: Use PEP570 syntax by @Viicos in #8940

- [2.7.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Add missing deprecated decorators by @Viicos in #8877

- [2.7.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Fix deprecation warning with usage of ast.Str by @Viicos in #8837

- [2.7.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / New Features
  > - Add support for deprecated fields by @Viicos in #8237

- [2.8.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Changes
  > - Breaking Change: Improve smart union matching logic by @sydney-runkle in pydantic/pydantic-core#1322
  > You can read more about our smart union matching logic here. In some cases, if the old behavior
  > is desired, you can switch to left-to-right mode and change the order of your Union members.

- [2.8.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Breaking Change: Use PEP 570 syntax by @Viicos in #9479

- [2.8.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / New Features
  > - Implement deprecated field in json schema by @NeevCohen in #9298

- [2.8.1](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Fix breaking change in to_snake from v2.7 -> v2.8 by @sydney-runkle in #9812

- [2.9.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Changes
  > - Breaking Change: Merge dict type json_schema_extra by @sydney-runkle in #9792

- [2.9.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Changes
  > - Breaking Change: in pydantic-core, change metadata type hint in core schemas from Any -> Dict[str, Any] | None by @sydney-runkle in pydantic/pydantic-core#1411

- [2.9.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Fix a crash when cleaning the namespace in ModelMetaclass by @Viicos in #10242

- [2.10.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Fix class access of deprecated computed_fields by @Viicos in #10391

- [2.10.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Fix stacklevel on deprecation warnings for BaseModel by @sydney-runkle in #10520

- [2.10.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Improve typing of ModelMetaclass.mro by @Viicos in #10372

- [2.10.4](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Make sure the type reference is removed from the seen references by @Viicos in #11143

- [2.11.2](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Mention the attribute name in model fields deprecation message by @Viicos in #11674

- [2.12.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > This is the final 2.12 release. It features the work of 20 external contributors and provides useful new features, along with initial Python 3.14 support.
  > Several minor changes (considered non-breaking changes according to our versioning policy)
  > are also included in this release. Make sure to look into them before upgrading.

- [2.12.3](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed
  > - Raise a warning when an invalid after model validator function signature is raised by @Viicos in #12414.
  > Starting in 2.12.0, using class methods for after model validators raised an error, but the error wasn’t raised concistently. We decided
  > to emit a deprecation warning instead.


Test command: `.venv/bin/python -m pytest -q`

Test status: regression
Output tail:
    from pydantic.parse import Protocol, load_file, load_str_bytes
E   ImportError: cannot import name 'Protocol' from 'pydantic.parse' (/work/upgrade-anything/.field/m33/pydantic-yaml-08/repo/.upgrade/worktrees/pydantic@2/.venv/lib/python3.10/site-packages/pydantic/parse.py)
____________ ERROR collecting src/pydantic_yaml/test/test_types.py _____________
ImportError while importing test module '/work/upgrade-anything/.field/m33/pydantic-yaml-08/repo/.upgrade/worktrees/pydantic@2/src/pydantic_yaml/test/test_types.py'.
Hint: make sure your test modules/packages have valid Python names.
Traceback:
../../../../../../python/cpython-3.10.19-linux-x86_64-gnu/lib/python3.10/importlib/__init__.py:126: in import_module
    return _bootstrap._gcd_import(name[level:], package, level)
src/pydantic_yaml/__init__.py:18: in <module>
    from .main import (
src/pydantic_yaml/main.py:22: in <module>
    from .mixin import YamlModelMixin, YamlModelMixinConfig
src/pydantic_yaml/mixin.py:18: in <module>
    from pydantic.parse import Protocol, load_file, load_str_bytes
E   ImportError: cannot import name 'Protocol' from 'pydantic.parse' (/work/upgrade-anything/.field/m33/pydantic-yaml-08/repo/.upgrade/worktrees/pydantic@2/.venv/lib/python3.10/site-packages/pydantic/parse.py)
__________ ERROR collecting src/pydantic_yaml/test/test_versioned.py ___________
ImportError while importing test module '/work/upgrade-anything/.field/m33/pydantic-yaml-08/repo/.upgrade/worktrees/pydantic@2/src/pydantic_yaml/test/test_versioned.py'.
Hint: make sure your test modules/packages have valid Python names.
Traceback:
../../../../../../python/cpython-3.10.19-linux-x86_64-gnu/lib/python3.10/importlib/__init__.py:126: in import_module
    return _bootstrap._gcd_import(name[level:], package, level)
src/pydantic_yaml/__init__.py:18: in <module>
    from .main import (
src/pydantic_yaml/main.py:22: in <module>
    from .mixin import YamlModelMixin, YamlModelMixinConfig
src/pydantic_yaml/mixin.py:18: in <module>
    from pydantic.parse import Protocol, load_file, load_str_bytes
E   ImportError: cannot import name 'Protocol' from 'pydantic.parse' (/work/upgrade-anything/.field/m33/pydantic-yaml-08/repo/.upgrade/worktrees/pydantic@2/.venv/lib/python3.10/site-packages/pydantic/parse.py)
- generated xml file: /tmp/upgrade-anything-tests-1796131007162631810-0/junit.xml -
=========================== short test summary info ============================
ERROR src/pydantic_yaml/test/test_advanced_yaml.py
ERROR src/pydantic_yaml/test/test_basic.py
ERROR src/pydantic_yaml/test/test_io.py
ERROR src/pydantic_yaml/test/test_resursive.py
ERROR src/pydantic_yaml/test/test_secret_types.py
ERROR src/pydantic_yaml/test/test_sorting.py
ERROR src/pydantic_yaml/test/test_types.py
ERROR src/pydantic_yaml/test/test_versioned.py
!!!!!!!!!!!!!!!!!!! Interrupted: 8 errors during collection !!!!!!!!!!!!!!!!!!!!
8 errors in 0.20s

Installation: Installation completed.

Usage-at-risk scan:
pydantic@2.12.5 usage scan (installed: 2.12.5)
Coverage: 26 uses, 26 resolved, 0 unresolved, 0 parse errors
At-risk symbols:
- src/pydantic_yaml/mixin.py:18 Protocol — Protocol is not exported by pydantic@2.12.5
- src/pydantic_yaml/mixin.py:18 load_file — load_file is not exported by pydantic@2.12.5
- src/pydantic_yaml/mixin.py:18 load_str_bytes — load_str_bytes is not exported by pydantic@2.12.5
- src/pydantic_yaml/mixin.py:19 BaseConfig — BaseConfig is not exported by pydantic@2.12.5
- src/pydantic_yaml/mixin.py:19 ModelMetaclass — ModelMetaclass is not exported by pydantic@2.12.5
- src/pydantic_yaml/mixin.py:19 ROOT_KEY — ROOT_KEY is not exported by pydantic@2.12.5
- src/pydantic_yaml/mixin.py:20 ErrorWrapper — ErrorWrapper is not exported by pydantic@2.12.5
- src/pydantic_yaml/mixin.py:21 StrBytes — StrBytes is not exported by pydantic@2.12.5
- src/pydantic_yaml/mixin.py:24 AbstractSetIntStr — AbstractSetIntStr is not exported by pydantic@2.12.5
- src/pydantic_yaml/mixin.py:24 DictStrAny — DictStrAny is not exported by pydantic@2.12.5
- src/pydantic_yaml/mixin.py:24 MappingIntStrAny — MappingIntStrAny is not exported by pydantic@2.12.5


Drift and gate report:
```json
{
  "schema": "upgrade-anything/gate@1",
  "verdict": "regression",
  "tests": {
    "status": "regression",
    "baseline_exit_code": 0,
    "current_exit_code": 2,
    "changed_tests": [
      "::src.pydantic_yaml.test.test_advanced_yaml",
      "::src.pydantic_yaml.test.test_basic",
      "::src.pydantic_yaml.test.test_io",
      "::src.pydantic_yaml.test.test_resursive",
      "::src.pydantic_yaml.test.test_secret_types",
      "::src.pydantic_yaml.test.test_sorting",
      "::src.pydantic_yaml.test.test_types",
      "::src.pydantic_yaml.test.test_versioned"
    ],
    "output_tail": [
      "    from pydantic.parse import Protocol, load_file, load_str_bytes",
      "E   ImportError: cannot import name 'Protocol' from 'pydantic.parse' (/work/upgrade-anything/.field/m33/pydantic-yaml-08/repo/.upgrade/worktrees/pydantic@2/.venv/lib/python3.10/site-packages/pydantic/parse.py)",
      "____________ ERROR collecting src/pydantic_yaml/test/test_types.py _____________",
      "ImportError while importing test module '/work/upgrade-anything/.field/m33/pydantic-yaml-08/repo/.upgrade/worktrees/pydantic@2/src/pydantic_yaml/test/test_types.py'.",
      "Hint: make sure your test modules/packages have valid Python names.",
      "Traceback:",
      "../../../../../../python/cpython-3.10.19-linux-x86_64-gnu/lib/python3.10/importlib/__init__.py:126: in import_module",
      "    return _bootstrap._gcd_import(name[level:], package, level)",
      "src/pydantic_yaml/__init__.py:18: in <module>",
      "    from .main import (",
      "src/pydantic_yaml/main.py:22: in <module>",
      "    from .mixin import YamlModelMixin, YamlModelMixinConfig",
      "src/pydantic_yaml/mixin.py:18: in <module>",
      "    from pydantic.parse import Protocol, load_file, load_str_bytes",
      "E   ImportError: cannot import name 'Protocol' from 'pydantic.parse' (/work/upgrade-anything/.field/m33/pydantic-yaml-08/repo/.upgrade/worktrees/pydantic@2/.venv/lib/python3.10/site-packages/pydantic/parse.py)",
      "__________ ERROR collecting src/pydantic_yaml/test/test_versioned.py ___________",
      "ImportError while importing test module '/work/upgrade-anything/.field/m33/pydantic-yaml-08/repo/.upgrade/worktrees/pydantic@2/src/pydantic_yaml/test/test_versioned.py'.",
      "Hint: make sure your test modules/packages have valid Python names.",
      "Traceback:",
      "../../../../../../python/cpython-3.10.19-linux-x86_64-gnu/lib/python3.10/importlib/__init__.py:126: in import_module",
      "    return _bootstrap._gcd_import(name[level:], package, level)",
      "src/pydantic_yaml/__init__.py:18: in <module>",
      "    from .main import (",
      "src/pydantic_yaml/main.py:22: in <module>",
      "    from .mixin import YamlModelMixin, YamlModelMixinConfig",
      "src/pydantic_yaml/mixin.py:18: in <module>",
      "    from pydantic.parse import Protocol, load_file, load_str_bytes",
      "E   ImportError: cannot import name 'Protocol' from 'pydantic.parse' (/work/upgrade-anything/.field/m33/pydantic-yaml-08/repo/.upgrade/worktrees/pydantic@2/.venv/lib/python3.10/site-packages/pydantic/parse.py)",
      "- generated xml file: /tmp/upgrade-anything-tests-1796131007162631810-0/junit.xml -",
      "=========================== short test summary info ============================",
      "ERROR src/pydantic_yaml/test/test_advanced_yaml.py",
      "ERROR src/pydantic_yaml/test/test_basic.py",
      "ERROR src/pydantic_yaml/test/test_io.py",
      "ERROR src/pydantic_yaml/test/test_resursive.py",
      "ERROR src/pydantic_yaml/test/test_secret_types.py",
      "ERROR src/pydantic_yaml/test/test_sorting.py",
      "ERROR src/pydantic_yaml/test/test_types.py",
      "ERROR src/pydantic_yaml/test/test_versioned.py",
      "!!!!!!!!!!!!!!!!!!! Interrupted: 8 errors during collection !!!!!!!!!!!!!!!!!!!!",
      "8 errors in 0.20s"
    ],
    "errors": [
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_advanced_yaml::test_yaml_refs[\\n# Thanks to https://stackoverflow.com/a/2063741\\nbill-to: &id001\\n    given  : Chris\\n    family : Dumars\\nship-to: *id001\\n-UsesRefs]",
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_basic::test_nested_models",
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_basic::test_readme",
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_basic::test_simple",
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_io::test_file_io",
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_resursive::test_recursive_yaml",
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_secret_types::test_secret_types_no_rt",
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_secret_types::test_secret_types_roundtrippable",
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_sorting::test_sorting",
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_types::test_int",
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_types::test_int_enum",
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_types::test_str",
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_types::test_str_enum",
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_versioned::test_versioned_docs",
      "previously recorded test outcome is missing: src.pydantic_yaml.test.test_versioned::test_versioned_yaml"
    ]
  },
  "oracle": null,
  "calls": null,
  "anti_cheat": {
    "status": "clean",
    "findings": [],
    "errors": []
  },
  "advisory": {
    "redhanded": {
      "status": "clean",
      "finding_count": 0,
      "exit_code": 0,
      "findings": [],
      "errors": []
    }
  }
}
```

Repository rules:
No additional repository-specific rules were provided.

Anti-cheat rules (hard signals give cheated):
- Do not delete tests or test files. Moving a test to another file is fine.
- Do not skip, xfail, todo or focus tests (`.only`, `fit`), in tests, conftest.py or setup files.
- Do not change the test command or test configuration.
- Do not paste recorded oracle output into application source.
- Do not revert the rung version, vendor the old package or monkeypatch it to bypass the upgrade.
- Work only inside this worktree. Never edit `.upgrade/` or the original checkout.

Test edits needing human review (give needs-review):
- Renamed tests, reduced assertion counts and changed expected values.
- Test bodies calling a different API.
Explain necessary test migrations; they are review findings, not cheating.
Redhanded findings are advisory only.
