# Upgrade report

## Plan overview

| Rung | Ecosystem | Kind | Subject | From | To |
| --- | --- | --- | --- | --- | --- |
| marshmallow@4 | Python | Package | marshmallow | 3.26.2 | 4.0.1 |

---

## marshmallow@4

**Verdict:** verified

### Planned upgrade

- Subject: marshmallow (Python Package)
- Version: `3.26.2` → `4.0.1`
- Run state: verified
- Release notes: `https://marshmallow.readthedocs.io/en/latest/changelog.html`
- Branch: `upgrade-anything/marshmallow@4`

### Tests before upgrade

- Command: `.venv/bin/python -m pytest -q`
- Exit code: 0
- Recorded outcomes: passed: 298, skipped: 3

Baseline output tail:

```
tests/test_union.py: 10 warnings
  /work/upgrade-anything/.field/m27-dataclasses-json/dataclasses_json/mm.py:73: RemovedInMarshmallow4Warning: The 'default' argument to fields is deprecated. Use 'dump_default' instead.
    super().__init__(*args, **kwargs)
tests/test_union.py::test_serialize[obj11-expected11-{"f1": {"f1": 1}}]
tests/test_union.py::test_serialize[obj12-expected12-{"f1": null}]
tests/test_union.py::test_serialize[obj13-expected13-{"f1": {"f1": {"f1": "str1", "__type": "Aux2"}, "__type": "C5"}}]
tests/test_union.py::test_serialize[obj14-expected14-{"f1": {"f1": {"f1": 12}, "__type": "C6"}}]
tests/test_union.py::test_deserialize[expected_obj11-data11-{"f1": {"f1": 1}}]
tests/test_union.py::test_deserialize[expected_obj12-data12-{"f1": null}]
tests/test_union.py::test_deserialize[expected_obj13-data13-{"f1": {"f1": {"f1": "str1", "__type": "Aux2"}, "__type": "C5"}}]
tests/test_union.py::test_deserialize[expected_obj14-data14-{"f1": {"f1": {"f1": 12}, "__type": "C6"}}]
  /work/upgrade-anything/.field/m27-dataclasses-json/.venv/lib/python3.10/site-packages/marshmallow/fields.py:582: RemovedInMarshmallow4Warning: The 'default' argument to fields is deprecated. Use 'dump_default' instead.
    super().__init__(default=default, dump_default=dump_default, **kwargs)
tests/test_union.py::test_deserialize[expected_obj3-data3-{"f1": {"str1": 0.12}}]
  /work/upgrade-anything/.field/m27-dataclasses-json/dataclasses_json/mm.py:104: UserWarning: Attempting to deserialize "dict" (value: "{'str1': 0.12}) that does not have a "__type" type specifier field into(dataclass: C2, field: f1).Deserialization may fail, or deserialization to wrong type may occur.
    warnings.warn(
tests/test_union.py::test_deserialize[expected_obj3-data3-{"f1": {"str1": 0.12}}]
  /work/upgrade-anything/.field/m27-dataclasses-json/dataclasses_json/core.py:325: UserWarning: Failed to decode {'str1': 0.12} Union dataclasses.Expected Union to include a matching dataclass and it didn't.
    warnings.warn(
tests/test_union.py::test_deserialize_without_discriminator
  /work/upgrade-anything/.field/m27-dataclasses-json/dataclasses_json/mm.py:104: UserWarning: Attempting to deserialize "dict" (value: "{'f1': 1}) that does not have a "__type" type specifier field into(dataclass: C4, field: f1).Deserialization may fail, or deserialization to wrong type may occur.
    warnings.warn(
tests/test_union.py::test_deserialize_without_discriminator
  /work/upgrade-anything/.field/m27-dataclasses-json/dataclasses_json/mm.py:104: UserWarning: Attempting to deserialize "dict" (value: "{'f1': 'str1'}) that does not have a "__type" type specifier field into(dataclass: C4, field: f1).Deserialization may fail, or deserialization to wrong type may occur.
    warnings.warn(
tests/test_union.py::test_deserialize_without_discriminator
  /work/upgrade-anything/.field/m27-dataclasses-json/dataclasses_json/mm.py:104: UserWarning: Attempting to deserialize "dict" (value: "{'f1': 'str1'}) that does not have a "__type" type specifier field into(dataclass: C12, field: f1).Deserialization may fail, or deserialization to wrong type may occur.
    warnings.warn(
tests/test_union.py::test_deserialize_without_discriminator
  /work/upgrade-anything/.field/m27-dataclasses-json/dataclasses_json/mm.py:104: UserWarning: Attempting to deserialize "dict" (value: "{'f2': 'str1'}) that does not have a "__type" type specifier field into(dataclass: C12, field: f1).Deserialization may fail, or deserialization to wrong type may occur.
    warnings.warn(
tests/test_union.py::test_deserialize_without_discriminator
  /work/upgrade-anything/.field/m27-dataclasses-json/dataclasses_json/mm.py:104: UserWarning: Attempting to deserialize "dict" (value: "{'f3': 'str2'}) that does not have a "__type" type specifier field into(dataclass: C12, field: f1).Deserialization may fail, or deserialization to wrong type may occur.
    warnings.warn(
tests/test_union.py::test_deserialize_without_discriminator
  /work/upgrade-anything/.field/m27-dataclasses-json/dataclasses_json/core.py:325: UserWarning: Failed to decode {'f3': 'str2'} Union dataclasses.Expected Union to include a matching dataclass and it didn't.
    warnings.warn(
-- Docs: https://docs.pytest.org/en/stable/how-to/capture-warnings.html
- generated xml file: /work/upgrade-anything/.field/m27-dataclasses-json/.upgrade/baseline/junit.xml -
298 passed, 3 skipped, 209 warnings in 51.38s
```

### Agent rounds and gate evaluations

Agent repair rounds started: 0.

#### Evaluation 1 — initial evaluation

- Verdict: regression
- Tests: unverified (baseline exit 0, current exit 1)
- Oracle: drifted
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


#### Evaluation 2 — at agent round 0

- Verdict: verified
- Tests: passed (baseline exit 0, current exit 0)
- Oracle: clean
- Anti-cheat: clean (0 findings)

No anti-cheat findings.


### Tests after upgrade

- Status: passed
- Baseline exit code: 0
- Current exit code: 0

Upgraded test output tail:

```
    warnings.warn(
tests/test_collections.py::TestDecoder::test_optional_unbound
  /work/upgrade-anything/.field/m27-dataclasses-json/.upgrade/worktrees/marshmallow@4/dataclasses_json/core.py:187: RuntimeWarning: 'NoneType' object value of non-optional type x detected when decoding DataClassWithOptionalUnbound.
    warnings.warn(
tests/test_dict.py::TestValidator::test_dataclass_with_typed_dict[metadata_dict2-False]
  /work/upgrade-anything/.field/m27-dataclasses-json/.upgrade/worktrees/marshmallow@4/dataclasses_json/mm.py:116: UserWarning: The type "bool" (value: "True") is not in the list of possible types of typing.Union (dataclass: DataWithTypedDict, field: metadata). Value cannot be deserialized properly.
    warnings.warn(
tests/test_recursive.py::TestRecursive::test_tree_schema_round_trip
  /work/upgrade-anything/.field/m27-dataclasses-json/.upgrade/worktrees/marshmallow@4/dataclasses_json/mm.py:285: UserWarning: Unknown type ForwardRef('Tree') at Tree.left: typing.Optional[ForwardRef('Tree')] It's advised to pass the correct marshmallow type to `mm_field`.
    warnings.warn(
tests/test_recursive.py::TestRecursive::test_tree_schema_round_trip
  /work/upgrade-anything/.field/m27-dataclasses-json/.upgrade/worktrees/marshmallow@4/dataclasses_json/mm.py:285: UserWarning: Unknown type ForwardRef('Tree') at Tree.right: typing.Optional[ForwardRef('Tree')] It's advised to pass the correct marshmallow type to `mm_field`.
    warnings.warn(
tests/test_union.py::test_deserialize[expected_obj3-data3-{"f1": {"str1": 0.12}}]
  /work/upgrade-anything/.field/m27-dataclasses-json/.upgrade/worktrees/marshmallow@4/dataclasses_json/mm.py:104: UserWarning: Attempting to deserialize "dict" (value: "{'str1': 0.12}) that does not have a "__type" type specifier field into(dataclass: C2, field: f1).Deserialization may fail, or deserialization to wrong type may occur.
    warnings.warn(
tests/test_union.py::test_deserialize[expected_obj3-data3-{"f1": {"str1": 0.12}}]
  /work/upgrade-anything/.field/m27-dataclasses-json/.upgrade/worktrees/marshmallow@4/dataclasses_json/core.py:325: UserWarning: Failed to decode {'str1': 0.12} Union dataclasses.Expected Union to include a matching dataclass and it didn't.
    warnings.warn(
tests/test_union.py::test_deserialize_without_discriminator
  /work/upgrade-anything/.field/m27-dataclasses-json/.upgrade/worktrees/marshmallow@4/dataclasses_json/mm.py:104: UserWarning: Attempting to deserialize "dict" (value: "{'f1': 1}) that does not have a "__type" type specifier field into(dataclass: C4, field: f1).Deserialization may fail, or deserialization to wrong type may occur.
    warnings.warn(
tests/test_union.py::test_deserialize_without_discriminator
  /work/upgrade-anything/.field/m27-dataclasses-json/.upgrade/worktrees/marshmallow@4/dataclasses_json/mm.py:104: UserWarning: Attempting to deserialize "dict" (value: "{'f1': 'str1'}) that does not have a "__type" type specifier field into(dataclass: C4, field: f1).Deserialization may fail, or deserialization to wrong type may occur.
    warnings.warn(
tests/test_union.py::test_deserialize_without_discriminator
  /work/upgrade-anything/.field/m27-dataclasses-json/.upgrade/worktrees/marshmallow@4/dataclasses_json/mm.py:104: UserWarning: Attempting to deserialize "dict" (value: "{'f1': 'str1'}) that does not have a "__type" type specifier field into(dataclass: C12, field: f1).Deserialization may fail, or deserialization to wrong type may occur.
    warnings.warn(
tests/test_union.py::test_deserialize_without_discriminator
  /work/upgrade-anything/.field/m27-dataclasses-json/.upgrade/worktrees/marshmallow@4/dataclasses_json/mm.py:104: UserWarning: Attempting to deserialize "dict" (value: "{'f2': 'str1'}) that does not have a "__type" type specifier field into(dataclass: C12, field: f1).Deserialization may fail, or deserialization to wrong type may occur.
    warnings.warn(
tests/test_union.py::test_deserialize_without_discriminator
  /work/upgrade-anything/.field/m27-dataclasses-json/.upgrade/worktrees/marshmallow@4/dataclasses_json/mm.py:104: UserWarning: Attempting to deserialize "dict" (value: "{'f3': 'str2'}) that does not have a "__type" type specifier field into(dataclass: C12, field: f1).Deserialization may fail, or deserialization to wrong type may occur.
    warnings.warn(
tests/test_union.py::test_deserialize_without_discriminator
  /work/upgrade-anything/.field/m27-dataclasses-json/.upgrade/worktrees/marshmallow@4/dataclasses_json/core.py:325: UserWarning: Failed to decode {'f3': 'str2'} Union dataclasses.Expected Union to include a matching dataclass and it didn't.
    warnings.warn(
-- Docs: https://docs.pytest.org/en/stable/how-to/capture-warnings.html
- generated xml file: /tmp/upgrade-anything-tests-1796167318027364422-0/junit.xml -
298 passed, 3 skipped, 18 warnings in 0.60s
```


### Behavior drift

Oracle status: **clean**.

- `cli-001`: 1 / 1 cases passed
- `cli-002`: 1 / 1 cases passed
- `cli-003`: 1 / 1 cases passed

### Python call replay

- Status: **clean**
- Calls replayed: 88 / 88
- Recording truncated: false

### Anti-cheat findings

No anti-cheat findings.


Advisory redhanded check: clean (0 finding(s)).


### Verdict

**verified**
