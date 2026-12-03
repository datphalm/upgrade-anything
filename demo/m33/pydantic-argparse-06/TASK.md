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

- [2.10.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Fix class access of deprecated computed_fields by @Viicos in #10391

- [2.10.0](https://pydantic.dev/docs/validation/latest/get-started/changelog/)
  > What’s Changed / Fixes
  > - Fix stacklevel on deprecation warnings for BaseModel by @sydney-runkle in #10520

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

Test status: unverified
Output tail:
/work/upgrade-anything/.field/m33/pydantic-argparse-06/repo/.upgrade/worktrees/pydantic@2/.venv/lib/python3.10/site-packages/_pytest/config/__init__.py:329: PluggyTeardownRaisedWarning: A plugin raised an exception during an old-style hookwrapper teardown.
Plugin: helpconfig, Hook: pytest_cmdline_parse
ConftestImportFailure: AttributeError: module 'pydantic' has no attribute 'fields' (from /work/upgrade-anything/.field/m33/pydantic-argparse-06/repo/.upgrade/worktrees/pydantic@2/tests/conftest.py)
For more information see https://pluggy.readthedocs.io/en/stable/api_reference.html#pluggy.PluggyTeardownRaisedWarning
  config = pluginmanager.hook.pytest_cmdline_parse(
ImportError while loading conftest '/work/upgrade-anything/.field/m33/pydantic-argparse-06/repo/.upgrade/worktrees/pydantic@2/tests/conftest.py'.
tests/conftest.py:21: in <module>
    from pydantic_argparse.argparse import actions
pydantic_argparse/__init__.py:12: in <module>
    from pydantic_argparse.argparse import ArgumentParser
pydantic_argparse/argparse/__init__.py:13: in <module>
    from pydantic_argparse.argparse.parser import ArgumentParser
pydantic_argparse/argparse/parser.py:26: in <module>
    from pydantic_argparse import parsers
pydantic_argparse/parsers/__init__.py:11: in <module>
    from pydantic_argparse.parsers import boolean
pydantic_argparse/parsers/boolean.py:17: in <module>
    from pydantic_argparse import utils
pydantic_argparse/utils/__init__.py:12: in <module>
    from pydantic_argparse.utils.utils import argument_description
pydantic_argparse/utils/utils.py:136: in <module>
    field: pydantic.fields.ModelField,
.venv/lib/python3.10/site-packages/pydantic/__init__.py:437: in __getattr__
    return _getattr_migration(attr_name)
.venv/lib/python3.10/site-packages/pydantic/_migration.py:314: in wrapper
    raise AttributeError(f'module {module!r} has no attribute {name!r}')
E   AttributeError: module 'pydantic' has no attribute 'fields'. Did you mean: 'Field'?

Installation: Installation completed.

Usage-at-risk scan:
pydantic@2.12.5 usage scan (installed: 2.12.5)
Coverage: 132 uses, 132 resolved, 0 unresolved, 0 parse errors
At-risk symbols: none detected.


Drift and gate report:
```json
{
  "schema": "upgrade-anything/gate@1",
  "verdict": "unverified",
  "tests": {
    "status": "unverified",
    "baseline_exit_code": 0,
    "current_exit_code": 4,
    "changed_tests": [],
    "output_tail": [
      "/work/upgrade-anything/.field/m33/pydantic-argparse-06/repo/.upgrade/worktrees/pydantic@2/.venv/lib/python3.10/site-packages/_pytest/config/__init__.py:329: PluggyTeardownRaisedWarning: A plugin raised an exception during an old-style hookwrapper teardown.",
      "Plugin: helpconfig, Hook: pytest_cmdline_parse",
      "ConftestImportFailure: AttributeError: module 'pydantic' has no attribute 'fields' (from /work/upgrade-anything/.field/m33/pydantic-argparse-06/repo/.upgrade/worktrees/pydantic@2/tests/conftest.py)",
      "For more information see https://pluggy.readthedocs.io/en/stable/api_reference.html#pluggy.PluggyTeardownRaisedWarning",
      "  config = pluginmanager.hook.pytest_cmdline_parse(",
      "ImportError while loading conftest '/work/upgrade-anything/.field/m33/pydantic-argparse-06/repo/.upgrade/worktrees/pydantic@2/tests/conftest.py'.",
      "tests/conftest.py:21: in <module>",
      "    from pydantic_argparse.argparse import actions",
      "pydantic_argparse/__init__.py:12: in <module>",
      "    from pydantic_argparse.argparse import ArgumentParser",
      "pydantic_argparse/argparse/__init__.py:13: in <module>",
      "    from pydantic_argparse.argparse.parser import ArgumentParser",
      "pydantic_argparse/argparse/parser.py:26: in <module>",
      "    from pydantic_argparse import parsers",
      "pydantic_argparse/parsers/__init__.py:11: in <module>",
      "    from pydantic_argparse.parsers import boolean",
      "pydantic_argparse/parsers/boolean.py:17: in <module>",
      "    from pydantic_argparse import utils",
      "pydantic_argparse/utils/__init__.py:12: in <module>",
      "    from pydantic_argparse.utils.utils import argument_description",
      "pydantic_argparse/utils/utils.py:136: in <module>",
      "    field: pydantic.fields.ModelField,",
      ".venv/lib/python3.10/site-packages/pydantic/__init__.py:437: in __getattr__",
      "    return _getattr_migration(attr_name)",
      ".venv/lib/python3.10/site-packages/pydantic/_migration.py:314: in wrapper",
      "    raise AttributeError(f'module {module!r} has no attribute {name!r}')",
      "E   AttributeError: module 'pydantic' has no attribute 'fields'. Did you mean: 'Field'?"
    ],
    "errors": [
      "previously recorded test outcome is missing: tests.argparse.test_actions::test_deep_unrecognised_args",
      "previously recorded test outcome is missing: tests.argparse.test_actions::test_invalid_command",
      "previously recorded test outcome is missing: tests.argparse.test_actions::test_unrecognised_args",
      "previously recorded test outcome is missing: tests.argparse.test_actions::test_valid_command",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_01-argument_field0]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_02-argument_field1]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_03-argument_field2]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_04-argument_field3]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_05-argument_field4]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_06-argument_field5]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_07-argument_field6]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_08-argument_field7]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_09-argument_field8]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_10-argument_field9]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_11-argument_field10]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_12-argument_field11]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_13-argument_field12]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_14-argument_field13]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_15-argument_field14]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_16-argument_field15]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_17-argument_field16]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_18-argument_field17]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_19-argument_field18]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_20-argument_field19]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_21-argument_field20]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_22-argument_field21]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_23-argument_field22]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_24-argument_field23]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_25-argument_field24]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_26-argument_field25]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_27-argument_field26]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_28-argument_field27]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_29-argument_field28]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_30-argument_field29]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_31-argument_field30]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_32-argument_field31]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_33-argument_field32]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_34-argument_field33]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_35-argument_field34]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_36-argument_field35]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_37-argument_field36]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_38-argument_field37]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_39-argument_field38]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_40-argument_field39]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_41-argument_field40]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_42-argument_field41]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_43-argument_field42]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_44-argument_field43]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_45-argument_field44]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_46-argument_field45]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_47-argument_field46]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_48-argument_field47]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_49-argument_field48]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_50-argument_field49]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_51-argument_field50]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_52-argument_field51]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_53-argument_field52]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_54-argument_field53]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_55-argument_field54]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_56-argument_field55]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_57-argument_field56]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_58-argument_field57]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_59-argument_field58]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_60-argument_field59]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_61-argument_field60]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_62-argument_field61]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_63-argument_field62]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_64-argument_field63]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_65-argument_field64]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_argument_descriptions[arg_66-argument_field65]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-DD-CC-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-DD-CC-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-DD-CC-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-DD-CC-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-DD-None-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-DD-None-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-DD-None-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-DD-None-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-None-CC-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-None-CC-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-None-CC-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-None-CC-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-None-None-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-None-None-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-None-None-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-False-None-None-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-DD-CC-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-DD-CC-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-DD-CC-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-DD-CC-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-DD-None-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-DD-None-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-DD-None-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-DD-None-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-None-CC-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-None-CC-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-None-CC-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-None-CC-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-None-None-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-None-None-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-None-None-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[False-True-None-None-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-DD-CC-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-DD-CC-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-DD-CC-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-DD-CC-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-DD-None-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-DD-None-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-DD-None-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-DD-None-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-None-CC-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-None-CC-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-None-CC-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-None-CC-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-None-None-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-None-None-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-None-None-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-False-None-None-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-DD-CC-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-DD-CC-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-DD-CC-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-DD-CC-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-DD-None-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-DD-None-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-DD-None-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-DD-None-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-None-CC-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-None-CC-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-None-CC-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-None-CC-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-None-None-BB-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-None-None-BB-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-None-None-None-AA]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_create_argparser[True-True-None-None-None-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_help_message",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Deque-argument_default25---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Deque-argument_default43-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Deque-argument_default6---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Dict-argument_default26---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Dict-argument_default44-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Dict-argument_default7---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-FrozenSet-argument_default24---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-FrozenSet-argument_default42-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-FrozenSet-argument_default5---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-List-argument_default2---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-List-argument_default21---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-List-argument_default39-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Literal-argument_default13---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Literal-argument_default14---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Literal-argument_default31---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Literal-argument_default32---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Literal-argument_default50-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Literal-argument_default51-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid0]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid10]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid11]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid12]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid13]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid14]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid15]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid16]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid1]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid2]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid3]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid4]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid5]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid6]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid7]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid8]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test invalid9]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test0]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test10]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test11]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test12]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test13]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test14]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test15]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test1]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test2]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test3]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test4]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test5]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test6]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test7]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test8]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-None---test9]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-argument_default91-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-argument_default92-invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-argument_default93-test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Optional-argument_default94-test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Set-argument_default23---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Set-argument_default4---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Set-argument_default41-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-TestCommand-argument_default87-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-TestCommand-argument_default88-invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-TestCommands-argument_default89-test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-TestCommands-argument_default90-test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-TestEnum-argument_default16---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-TestEnum-argument_default34---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-TestEnum-argument_default53-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-TestEnumSingle-argument_default15---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-TestEnumSingle-argument_default33---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-TestEnumSingle-argument_default52-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Tuple-argument_default22---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Tuple-argument_default3---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-Tuple-argument_default40-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-bool-argument_default12---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-bool-argument_default49-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-bytes-argument_default20---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-bytes-argument_default38-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-date-argument_default27---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-date-argument_default45-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-date-argument_default8---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-datetime-argument_default28---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-datetime-argument_default46-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-datetime-argument_default9---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-float-argument_default1---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-float-argument_default18---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-float-argument_default36-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-int-argument_default0---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-int-argument_default17---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-int-argument_default35-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-str-argument_default19---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-str-argument_default37-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-time-argument_default10---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-time-argument_default29---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-time-argument_default47-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-timedelta-argument_default11---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-timedelta-argument_default30---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[False-ArgumentError-timedelta-argument_default48-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Deque-argument_default25---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Deque-argument_default43-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Deque-argument_default6---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Dict-argument_default26---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Dict-argument_default44-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Dict-argument_default7---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-FrozenSet-argument_default24---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-FrozenSet-argument_default42-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-FrozenSet-argument_default5---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-List-argument_default2---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-List-argument_default21---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-List-argument_default39-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Literal-argument_default13---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Literal-argument_default14---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Literal-argument_default31---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Literal-argument_default32---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Literal-argument_default50-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Literal-argument_default51-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid0]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid10]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid11]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid12]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid13]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid14]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid15]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid16]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid1]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid2]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid3]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid4]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid5]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid6]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid7]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid8]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test invalid9]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test0]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test10]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test11]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test12]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test13]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test14]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test15]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test1]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test2]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test3]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test4]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test5]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test6]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test7]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test8]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-None---test9]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-argument_default91-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-argument_default92-invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-argument_default93-test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Optional-argument_default94-test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Set-argument_default23---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Set-argument_default4---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Set-argument_default41-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-TestCommand-argument_default87-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-TestCommand-argument_default88-invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-TestCommands-argument_default89-test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-TestCommands-argument_default90-test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-TestEnum-argument_default16---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-TestEnum-argument_default34---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-TestEnum-argument_default53-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-TestEnumSingle-argument_default15---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-TestEnumSingle-argument_default33---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-TestEnumSingle-argument_default52-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Tuple-argument_default22---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Tuple-argument_default3---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-Tuple-argument_default40-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-bool-argument_default12---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-bool-argument_default49-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-bytes-argument_default20---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-bytes-argument_default38-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-date-argument_default27---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-date-argument_default45-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-date-argument_default8---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-datetime-argument_default28---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-datetime-argument_default46-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-datetime-argument_default9---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-float-argument_default1---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-float-argument_default18---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-float-argument_default36-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-int-argument_default0---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-int-argument_default17---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-int-argument_default35-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-str-argument_default19---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-str-argument_default37-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-time-argument_default10---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-time-argument_default29---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-time-argument_default47-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-timedelta-argument_default11---test invalid]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-timedelta-argument_default30---test]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_invalid_arguments[True-SystemExit-timedelta-argument_default48-]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Deque-argument_default28---test a b c-result28]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Deque-argument_default48--result48]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Deque-argument_default8---test a b c-result8]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Dict-argument_default29---test {'a':2}-result29]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Dict-argument_default49--result49]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Dict-argument_default9---test {'a':2}-result9]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[FrozenSet-argument_default27---test a b c-result27]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[FrozenSet-argument_default47--result47]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[FrozenSet-argument_default7---test a b c-result7]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[List-argument_default24---test a b c-result24]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[List-argument_default4---test a b c-result4]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[List-argument_default44--result44]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Literal-A---test 1-1]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Literal-A---test-A]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Literal-A--A0]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Literal-A--A1]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Literal-argument_default16---test A-A]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Literal-argument_default17---test 1-1]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-A---no-test-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-A--A]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test 1-1]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test 123-123]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test 12:34-result72]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test 2021-12-25-result70]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test 2021-12-25T12:34-result71]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test 4.56-4.56]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test C-TestEnum.C]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test PT12H-result73]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test a b c-result64]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test a b c-result65]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test a b c-result66]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test a b c-result67]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test a b c-result68]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test bytes-bytes]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test hello-hello]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test {'a':2}-result69]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test-A]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test-TestEnumSingle.D]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None---test-True]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None0]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None10]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None11]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None12]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None13]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None14]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None15]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None16]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None17]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None18]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None1]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None2]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None3]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None4]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None5]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None6]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None7]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None8]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-None--None9]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-TestEnumSingle.D---no-test-None]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-TestEnumSingle.D--TestEnumSingle.D]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-argument_default109-test-result109]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-argument_default110-test cmd_01-result110]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-argument_default111-test cmd_02-result111]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-argument_default112-test cmd_03-result112]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-argument_default113-test cmd_01 --flag-result113]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-argument_default114-test cmd_02 --flag-result114]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Optional-argument_default115-test cmd_03 --flag-result115]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Set-argument_default26---test a b c-result26]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Set-argument_default46--result46]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Set-argument_default6---test a b c-result6]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[TestCommand-argument_default102-test-result102]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[TestCommands-argument_default103-test cmd_01-result103]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[TestCommands-argument_default104-test cmd_02-result104]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[TestCommands-argument_default105-test cmd_03-result105]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[TestCommands-argument_default106-test cmd_01 --flag-result106]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[TestCommands-argument_default107-test cmd_02 --flag-result107]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[TestCommands-argument_default108-test cmd_03 --flag-result108]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[TestEnum-TestEnum.B---test C-TestEnum.C]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[TestEnum-TestEnum.B--TestEnum.B]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[TestEnum-argument_default19---test C-TestEnum.C]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[TestEnumSingle-TestEnumSingle.D---test-TestEnumSingle.D]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[TestEnumSingle-TestEnumSingle.D--TestEnumSingle.D]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[TestEnumSingle-argument_default18---test D-TestEnumSingle.D]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Tuple-argument_default25---test a b c-result25]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Tuple-argument_default45--result45]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[Tuple-argument_default5---test a b c-result5]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[bool-False---test-True]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[bool-False--False]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[bool-True---no-test-False]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[bool-True--True]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[bool-argument_default14---test-True]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[bool-argument_default15---no-test-False]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[bytes-argument_default3---test bytes-bytes]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[bytes-bits---test bytes-bytes]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[bytes-bits--bits]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[date-argument_default10---test 2021-12-25-result10]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[date-argument_default30---test 2021-12-25-result30]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[date-argument_default50--result50]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[datetime-argument_default11---test 2021-12-25T12:34-result11]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[datetime-argument_default31---test 2021-04-03T02:00-result31]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[datetime-argument_default51--result51]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[float-1.23---test 4.56-4.56]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[float-1.23--1.23]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[float-argument_default1---test 4.56-4.56]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[int-456---test 123-123]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[int-456--456]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[int-argument_default0---test 123-123]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[str-argument_default2---test hello-hello]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[str-world---test hello-hello]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[str-world--world]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[time-argument_default12---test 12:34-result12]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[time-argument_default32---test 12:34-result32]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[time-argument_default52--result52]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[timedelta-argument_default13---test PT12H-result13]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[timedelta-argument_default33---test PT12H-result33]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_valid_arguments[timedelta-argument_default53--result53]",
      "previously recorded test outcome is missing: tests.argparse.test_parser::test_version_message",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_argument_description[A-5-A (default: 5)]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_argument_description[A-A-A (default: A)]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_argument_description[A-MISSING-A]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_argument_description[A-None-A (default: None)]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_argument_description[None-5-(default: 5)]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_argument_description[None-A-(default: A)]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_argument_description[None-MISSING-]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_argument_description[None-None-(default: None)]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_argument_name[test---test]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_argument_name[test_two---test-two]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Deque-Container0]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Deque-Container1]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Deque-deque0]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Deque-deque1]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Dict-Mapping0]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Dict-Mapping1]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Dict-dict0]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Dict-dict1]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[FrozenSet-Container0]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[FrozenSet-Container1]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[FrozenSet-frozenset0]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[FrozenSet-frozenset1]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[List-Container0]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[List-Container1]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[List-list0]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[List-list1]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Literal-Literal0]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Literal-Literal1]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Set-Container0]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Set-Container1]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Set-set0]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Set-set1]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[TestCommand-BaseModel]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[TestCommands-BaseModel]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[TestEnum-Enum]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[TestEnumSingle-Enum]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Tuple-Container0]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Tuple-Container1]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Tuple-tuple0]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[Tuple-tuple1]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[bool-bool]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[bytes-bytes]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[float-float]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[int-int]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_is_field_a[str-str]",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_namespace_to_dict",
      "previously recorded test outcome is missing: tests.utils.test_utils::test_type_caster"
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
