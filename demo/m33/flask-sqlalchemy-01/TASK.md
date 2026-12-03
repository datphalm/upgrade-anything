# Upgrade task

Rung: sqlalchemy@2 (1.4.54 to 2.0.58)

Changelog URL: https://docs.sqlalchemy.org/latest/changelog/index.html

Relevant release notes:
Release notes: available
Version range: (1.4.54, 2.0.58]
No entries matched at-risk symbols or breaking/removed/renamed/deprecated keywords.


Test command: `.venv/bin/python -m pytest -q`

Test status: regression
Output tail:
ERROR tests/test_basic_app.py::test_basic_insert - AttributeError: module 'sq...
ERROR tests/test_basic_app.py::test_query_recording - AttributeError: module ...
ERROR tests/test_basic_app.py::test_helper_api - AttributeError: module 'sqla...
ERROR tests/test_basic_app.py::test_persist_selectable - AttributeError: modu...
ERROR tests/test_binds.py::test_basic_binds - AttributeError: module 'sqlalch...
ERROR tests/test_binds.py::test_abstract_binds - AttributeError: module 'sqla...
ERROR tests/test_binds.py::test_polymorphic_bind - AttributeError: module 'sq...
ERROR tests/test_commit_on_teardown.py::test_commit_on_success - AttributeErr...
ERROR tests/test_commit_on_teardown.py::test_roll_back_on_failure - Attribute...
ERROR tests/test_model_class.py::test_repr - AttributeError: module 'sqlalche...
ERROR tests/test_pagination.py::test_query_paginate - AttributeError: module ...
ERROR tests/test_pagination.py::test_query_paginate_more_than_20 - AttributeE...
ERROR tests/test_pagination.py::test_paginate_min - AttributeError: module 's...
ERROR tests/test_query_class.py::test_default_query_class - AttributeError: m...
ERROR tests/test_query_property.py::test_app_bound - AttributeError: module '...
ERROR tests/test_query_property.py::test_get_or_404 - AttributeError: module ...
ERROR tests/test_query_property.py::test_first_or_404 - AttributeError: modul...
ERROR tests/test_regressions.py::test_joined_inheritance - AttributeError: mo...
ERROR tests/test_regressions.py::test_single_table_inheritance - AttributeErr...
ERROR tests/test_regressions.py::test_joined_inheritance_relation - Attribute...
ERROR tests/test_regressions.py::test_connection_binds - AttributeError: modu...
ERROR tests/test_sessions.py::test_default_session_scoping - AttributeError: ...
ERROR tests/test_sessions.py::test_insert_update_delete - AttributeError: mod...
ERROR tests/test_sessions.py::test_listen_to_session_event - AttributeError: ...
ERROR tests/test_signals.py::test_before_committed - AttributeError: module '...
ERROR tests/test_signals.py::test_model_signals - AttributeError: module 'sql...
ERROR tests/test_table_name.py::test_name - AttributeError: module 'sqlalchem...
ERROR tests/test_table_name.py::test_single_name - AttributeError: module 'sq...
ERROR tests/test_table_name.py::test_joined_name - AttributeError: module 'sq...
ERROR tests/test_table_name.py::test_mixin_id - AttributeError: module 'sqlal...
ERROR tests/test_table_name.py::test_mixin_attr - AttributeError: module 'sql...
ERROR tests/test_table_name.py::test_abstract_name - AttributeError: module '...
ERROR tests/test_table_name.py::test_complex_inheritance - AttributeError: mo...
ERROR tests/test_table_name.py::test_manual_name - AttributeError: module 'sq...
ERROR tests/test_table_name.py::test_primary_constraint - AttributeError: mod...
ERROR tests/test_table_name.py::test_no_access_to_class_property - AttributeE...
ERROR tests/test_table_name.py::test_metadata_has_table - AttributeError: mod...
ERROR tests/test_table_name.py::test_correct_error_for_no_primary_key - Attri...
ERROR tests/test_table_name.py::test_single_has_parent_table - AttributeError...
29 failed, 5 passed, 1 warning, 39 errors in 2.50s

Installation: Installation completed.

Usage-at-risk scan:
sqlalchemy@2.0.58 usage scan (installed: 2.0.58)
Coverage: 47 uses, 47 resolved, 0 unresolved, 0 parse errors
At-risk symbols: none detected.


Drift and gate report:
```json
{
  "schema": "upgrade-anything/gate@1",
  "verdict": "regression",
  "tests": {
    "status": "regression",
    "baseline_exit_code": 0,
    "current_exit_code": 1,
    "changed_tests": [
      "tests.test_basic_app::test_basic_insert",
      "tests.test_basic_app::test_helper_api",
      "tests.test_basic_app::test_persist_selectable",
      "tests.test_basic_app::test_query_recording",
      "tests.test_binds::test_abstract_binds",
      "tests.test_binds::test_basic_binds",
      "tests.test_binds::test_connector_cache",
      "tests.test_binds::test_polymorphic_bind",
      "tests.test_commit_on_teardown::test_commit_on_success",
      "tests.test_commit_on_teardown::test_roll_back_on_failure",
      "tests.test_config.TestConfigKeys::test_defaults",
      "tests.test_config.TestConfigKeys::test_deprecation_config_opt_max_overflow",
      "tests.test_config.TestConfigKeys::test_deprecation_config_opt_pool_recycle",
      "tests.test_config.TestConfigKeys::test_deprecation_config_opt_pool_size",
      "tests.test_config.TestConfigKeys::test_deprecation_config_opt_pool_timeout",
      "tests.test_config.TestConfigKeys::test_engine_creation_ok",
      "tests.test_config.TestConfigKeys::test_native_unicode_deprecation_config_opt",
      "tests.test_config.TestConfigKeys::test_native_unicode_deprecation_init_opt",
      "tests.test_config.TestConfigKeys::test_track_modifications_warning",
      "tests.test_config.TestConfigKeys::test_uri_binds_warning",
      "tests.test_config.TestCreateEngine::test_config_from_engine_options",
      "tests.test_config.TestCreateEngine::test_config_from_init",
      "tests.test_config.TestCreateEngine::test_convert_unicode_default_sa_13",
      "tests.test_config.TestCreateEngine::test_engine_echo_default",
      "tests.test_config.TestCreateEngine::test_engine_echo_true",
      "tests.test_config.TestCreateEngine::test_pool_class_default",
      "tests.test_config.TestCreateEngine::test_pool_class_nullpool",
      "tests.test_config.TestCreateEngine::test_pool_class_with_pool_size_zero",
      "tests.test_config::test_sqlite_relative_to_app_root",
      "tests.test_meta_data::test_custom_metadata",
      "tests.test_meta_data::test_default_metadata",
      "tests.test_model_class::test_custom_model_class",
      "tests.test_model_class::test_no_table_name",
      "tests.test_model_class::test_repr",
      "tests.test_pagination::test_paginate_min",
      "tests.test_pagination::test_query_paginate",
      "tests.test_pagination::test_query_paginate_more_than_20",
      "tests.test_query_class::test_custom_query_class",
      "tests.test_query_class::test_default_query_class",
      "tests.test_query_class::test_dont_override_model_default",
      "tests.test_query_property::test_app_bound",
      "tests.test_query_property::test_first_or_404",
      "tests.test_query_property::test_get_or_404",
      "tests.test_query_property::test_no_app_bound",
      "tests.test_regressions::test_connection_binds",
      "tests.test_regressions::test_joined_inheritance",
      "tests.test_regressions::test_joined_inheritance_relation",
      "tests.test_regressions::test_single_table_inheritance",
      "tests.test_sessions::test_default_session_scoping",
      "tests.test_sessions::test_insert_update_delete",
      "tests.test_sessions::test_listen_to_session_event",
      "tests.test_sessions::test_session_scoping_changing",
      "tests.test_signals::test_before_committed",
      "tests.test_signals::test_model_signals",
      "tests.test_sqlalchemy_includes::test_sqlalchemy_includes",
      "tests.test_table_name::test_abstract_name",
      "tests.test_table_name::test_complex_inheritance",
      "tests.test_table_name::test_correct_error_for_no_primary_key",
      "tests.test_table_name::test_joined_name",
      "tests.test_table_name::test_manual_name",
      "tests.test_table_name::test_metadata_has_table",
      "tests.test_table_name::test_mixin_attr",
      "tests.test_table_name::test_mixin_id",
      "tests.test_table_name::test_name",
      "tests.test_table_name::test_no_access_to_class_property",
      "tests.test_table_name::test_primary_constraint",
      "tests.test_table_name::test_single_has_parent_table",
      "tests.test_table_name::test_single_name"
    ],
    "output_tail": [
      "ERROR tests/test_basic_app.py::test_basic_insert - AttributeError: module 'sq...",
      "ERROR tests/test_basic_app.py::test_query_recording - AttributeError: module ...",
      "ERROR tests/test_basic_app.py::test_helper_api - AttributeError: module 'sqla...",
      "ERROR tests/test_basic_app.py::test_persist_selectable - AttributeError: modu...",
      "ERROR tests/test_binds.py::test_basic_binds - AttributeError: module 'sqlalch...",
      "ERROR tests/test_binds.py::test_abstract_binds - AttributeError: module 'sqla...",
      "ERROR tests/test_binds.py::test_polymorphic_bind - AttributeError: module 'sq...",
      "ERROR tests/test_commit_on_teardown.py::test_commit_on_success - AttributeErr...",
      "ERROR tests/test_commit_on_teardown.py::test_roll_back_on_failure - Attribute...",
      "ERROR tests/test_model_class.py::test_repr - AttributeError: module 'sqlalche...",
      "ERROR tests/test_pagination.py::test_query_paginate - AttributeError: module ...",
      "ERROR tests/test_pagination.py::test_query_paginate_more_than_20 - AttributeE...",
      "ERROR tests/test_pagination.py::test_paginate_min - AttributeError: module 's...",
      "ERROR tests/test_query_class.py::test_default_query_class - AttributeError: m...",
      "ERROR tests/test_query_property.py::test_app_bound - AttributeError: module '...",
      "ERROR tests/test_query_property.py::test_get_or_404 - AttributeError: module ...",
      "ERROR tests/test_query_property.py::test_first_or_404 - AttributeError: modul...",
      "ERROR tests/test_regressions.py::test_joined_inheritance - AttributeError: mo...",
      "ERROR tests/test_regressions.py::test_single_table_inheritance - AttributeErr...",
      "ERROR tests/test_regressions.py::test_joined_inheritance_relation - Attribute...",
      "ERROR tests/test_regressions.py::test_connection_binds - AttributeError: modu...",
      "ERROR tests/test_sessions.py::test_default_session_scoping - AttributeError: ...",
      "ERROR tests/test_sessions.py::test_insert_update_delete - AttributeError: mod...",
      "ERROR tests/test_sessions.py::test_listen_to_session_event - AttributeError: ...",
      "ERROR tests/test_signals.py::test_before_committed - AttributeError: module '...",
      "ERROR tests/test_signals.py::test_model_signals - AttributeError: module 'sql...",
      "ERROR tests/test_table_name.py::test_name - AttributeError: module 'sqlalchem...",
      "ERROR tests/test_table_name.py::test_single_name - AttributeError: module 'sq...",
      "ERROR tests/test_table_name.py::test_joined_name - AttributeError: module 'sq...",
      "ERROR tests/test_table_name.py::test_mixin_id - AttributeError: module 'sqlal...",
      "ERROR tests/test_table_name.py::test_mixin_attr - AttributeError: module 'sql...",
      "ERROR tests/test_table_name.py::test_abstract_name - AttributeError: module '...",
      "ERROR tests/test_table_name.py::test_complex_inheritance - AttributeError: mo...",
      "ERROR tests/test_table_name.py::test_manual_name - AttributeError: module 'sq...",
      "ERROR tests/test_table_name.py::test_primary_constraint - AttributeError: mod...",
      "ERROR tests/test_table_name.py::test_no_access_to_class_property - AttributeE...",
      "ERROR tests/test_table_name.py::test_metadata_has_table - AttributeError: mod...",
      "ERROR tests/test_table_name.py::test_correct_error_for_no_primary_key - Attri...",
      "ERROR tests/test_table_name.py::test_single_has_parent_table - AttributeError...",
      "29 failed, 5 passed, 1 warning, 39 errors in 2.50s"
    ],
    "errors": []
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
