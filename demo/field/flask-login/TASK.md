# Upgrade task

Rung: flask@3 (2.3.3 to 3.0.3)

Changelog URL: https://flask.palletsprojects.com/page/changes/

Relevant release notes:
Release notes: available
Version range: (2.3.3, 3.0.3]

- [3.0.0](https://flask.palletsprojects.com/page/changes/)
  > - 
  > Remove previously deprecated code. #5223


Test command: `.venv/bin/python -m pytest -q`

Test status: regression
Output tail:
==================================== ERRORS ====================================
_____________________ ERROR collecting tests/test_login.py _____________________
ImportError while importing test module '/work/upgrade-anything/.field/m27-flask-login/.upgrade/worktrees/flask@3/tests/test_login.py'.
Hint: make sure your test modules/packages have valid Python names.
Traceback:
../../../../python/cpython-3.10-linux-x86_64-gnu/lib/python3.10/importlib/__init__.py:126: in import_module
    return _bootstrap._gcd_import(name[level:], package, level)
tests/test_login.py:17: in <module>
    from flask_login import AnonymousUserMixin
src/flask_login/__init__.py:12: in <module>
    from .login_manager import LoginManager
src/flask_login/login_manager.py:33: in <module>
    from .utils import _create_identifier
src/flask_login/utils.py:14: in <module>
    from werkzeug.urls import url_decode
E   ImportError: cannot import name 'url_decode' from 'werkzeug.urls' (/work/upgrade-anything/.field/m27-flask-login/.upgrade/worktrees/flask@3/.venv/lib/python3.10/site-packages/werkzeug/urls.py)
- generated xml file: /tmp/upgrade-anything-tests-1796133520665251442-0/junit.xml -
=========================== short test summary info ============================
ERROR tests/test_login.py
!!!!!!!!!!!!!!!!!!!! Interrupted: 1 error during collection !!!!!!!!!!!!!!!!!!!!
1 error in 0.24s

Installation: Installation completed.

Usage-at-risk scan:
flask@3.0.3 usage scan (installed: 3.0.3)
Coverage: 22 uses, 22 resolved, 0 unresolved, 0 parse errors
At-risk symbols: none detected.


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
      "::tests.test_login"
    ],
    "output_tail": [
      "==================================== ERRORS ====================================",
      "_____________________ ERROR collecting tests/test_login.py _____________________",
      "ImportError while importing test module '/work/upgrade-anything/.field/m27-flask-login/.upgrade/worktrees/flask@3/tests/test_login.py'.",
      "Hint: make sure your test modules/packages have valid Python names.",
      "Traceback:",
      "../../../../python/cpython-3.10-linux-x86_64-gnu/lib/python3.10/importlib/__init__.py:126: in import_module",
      "    return _bootstrap._gcd_import(name[level:], package, level)",
      "tests/test_login.py:17: in <module>",
      "    from flask_login import AnonymousUserMixin",
      "src/flask_login/__init__.py:12: in <module>",
      "    from .login_manager import LoginManager",
      "src/flask_login/login_manager.py:33: in <module>",
      "    from .utils import _create_identifier",
      "src/flask_login/utils.py:14: in <module>",
      "    from werkzeug.urls import url_decode",
      "E   ImportError: cannot import name 'url_decode' from 'werkzeug.urls' (/work/upgrade-anything/.field/m27-flask-login/.upgrade/worktrees/flask@3/.venv/lib/python3.10/site-packages/werkzeug/urls.py)",
      "- generated xml file: /tmp/upgrade-anything-tests-1796133520665251442-0/junit.xml -",
      "=========================== short test summary info ============================",
      "ERROR tests/test_login.py",
      "!!!!!!!!!!!!!!!!!!!! Interrupted: 1 error during collection !!!!!!!!!!!!!!!!!!!!",
      "1 error in 0.24s"
    ],
    "errors": [
      "previously recorded test outcome is missing: tests.test_login.AboutTestCase::test_have_about_data",
      "previously recorded test outcome is missing: tests.test_login.AnonymousUserTestCase::test_values",
      "previously recorded test outcome is missing: tests.test_login.CookieEncodingTestCase::test_cookie_encoding",
      "previously recorded test outcome is missing: tests.test_login.CookieEncodingTestCase::test_cookie_encoding_with_key",
      "previously recorded test outcome is missing: tests.test_login.CustomTestClientTestCase::test_fresh_login_arg_to_test_client",
      "previously recorded test outcome is missing: tests.test_login.CustomTestClientTestCase::test_no_args_to_test_client",
      "previously recorded test outcome is missing: tests.test_login.CustomTestClientTestCase::test_session_protection_modes",
      "previously recorded test outcome is missing: tests.test_login.CustomTestClientTestCase::test_user_arg_to_test_client",
      "previously recorded test outcome is missing: tests.test_login.InitializationTestCase::test_class_init",
      "previously recorded test outcome is missing: tests.test_login.InitializationTestCase::test_init_app",
      "previously recorded test outcome is missing: tests.test_login.InitializationTestCase::test_no_user_loader_raises",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_authentication_is_fresh",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_confirm_login",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_decorators_are_disabled",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_defaults_anonymous",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_fresh_login_required_decorator",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_incorrect_id_logs_out",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_invalid_remember_cookie",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_login_inactive_user",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_login_inactive_user_forced",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_login_invalid_user_with_request",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_login_persists",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_login_persists_with_many_x_forwarded_for",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_login_persists_with_signle_x_forwarded_for",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_login_required_decorator",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_login_required_decorator_with_async",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_login_user",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_login_user_emits_signal",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_login_user_not_fresh",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_login_user_with_request",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_logout_emits_signal",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_logout_logs_out_current_user",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_logout_persists",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_logout_stays_logged_out_with_remember_me",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_logout_stays_logged_out_with_remember_me_custom_duration",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_logout_without_current_user",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_needs_refresh_aborts_401",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_needs_refresh_fires_flash_when_redirect_to_refresh_view",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_needs_refresh_fires_needs_refresh_signal",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_needs_refresh_flash_message_localized",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_needs_refresh_uses_handler",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_permanent_strong_session_protection_fires_signal",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_permanent_strong_session_protection_marks_session_unfresh",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_redirects_to_refresh_view",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_refresh_with_next_in_session",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_remember_me",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_remember_me_accepts_duration_as_int",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_remember_me_custom_duration",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_remember_me_custom_duration_uses_custom_cookie",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_remember_me_is_unfresh",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_remember_me_refresh_every_request",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_remember_me_uses_custom_cookie_parameters",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_remember_me_with_invalid_custom_duration_returns_500_resp",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_remember_me_with_invalid_duration_returns_500_response",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_requests_without_accessing_session",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_session_not_modified",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_session_protection_basic_fires_signal",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_session_protection_basic_marks_session_unfresh",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_session_protection_basic_passes_successive_requests",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_session_protection_basic_skips_when_remember_me",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_session_protection_skip_when_basic_and_anonymous",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_session_protection_skip_when_off_and_anonymous",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_session_protection_strong_deletes_session",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_session_protection_strong_fires_signal_user_agent",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_session_protection_strong_fires_signal_x_forwarded_for",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_session_protection_strong_passes_successive_requests",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_session_protection_strong_skips_when_remember_me",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_set_cookie_with_invalid_custom_duration_raises_exception",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_set_cookie_with_invalid_duration_raises_exception",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_set_login_view_without_blueprints",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_test_request_context_users_are_anonymous",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_unauthorized_aborts_with_401",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_unauthorized_fires_unauthorized_signal",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_unauthorized_flash_message_localized",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_unauthorized_flashes_message_with_login_view",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_unauthorized_redirects_to_login_view",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_unauthorized_uses_authorized_handler",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_unauthorized_uses_blueprint_login_view",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_unauthorized_with_next_in_session",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_unauthorized_with_next_in_strong_session",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_user_context_processor",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_user_loaded_from_cookie_fired",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_user_loaded_from_request_fired",
      "previously recorded test outcome is missing: tests.test_login.LoginTestCase::test_user_login_confirmed_signal_fired",
      "previously recorded test outcome is missing: tests.test_login.LoginViaRequestTestCase::test_defaults_anonymous",
      "previously recorded test outcome is missing: tests.test_login.LoginViaRequestTestCase::test_has_no_user_loader_callback",
      "previously recorded test outcome is missing: tests.test_login.LoginViaRequestTestCase::test_login_invalid_user_with_request",
      "previously recorded test outcome is missing: tests.test_login.LoginViaRequestTestCase::test_login_invalid_user_with_request_when_already_logged_in",
      "previously recorded test outcome is missing: tests.test_login.LoginViaRequestTestCase::test_login_user_with_request_does_not_modify_session",
      "previously recorded test outcome is missing: tests.test_login.LoginViaRequestTestCase::test_login_via_request",
      "previously recorded test outcome is missing: tests.test_login.LoginViaRequestTestCase::test_login_via_request_uses_cookie_when_already_logged_in",
      "previously recorded test outcome is missing: tests.test_login.LoginViaRequestTestCase::test_request_context_users_are_anonymous",
      "previously recorded test outcome is missing: tests.test_login.MethodViewLoginTestCase::test_options_call_exempt",
      "previously recorded test outcome is missing: tests.test_login.SecretKeyTestCase::test_bytes",
      "previously recorded test outcome is missing: tests.test_login.SecretKeyTestCase::test_default",
      "previously recorded test outcome is missing: tests.test_login.SecretKeyTestCase::test_native",
      "previously recorded test outcome is missing: tests.test_login.StaticTestCase::test_static_loads_anonymous",
      "previously recorded test outcome is missing: tests.test_login.StaticTestCase::test_static_loads_without_accessing_session",
      "previously recorded test outcome is missing: tests.test_login.StrictHostForRedirectsTestCase::test_unauthorized_ignores_host_from_x_forwarded_for_header",
      "previously recorded test outcome is missing: tests.test_login.StrictHostForRedirectsTestCase::test_unauthorized_uses_host_from_config_when_available",
      "previously recorded test outcome is missing: tests.test_login.StrictHostForRedirectsTestCase::test_unauthorized_uses_host_from_next_url",
      "previously recorded test outcome is missing: tests.test_login.StrictHostForRedirectsTestCase::test_unauthorized_uses_host_from_x_forwarded_for_header",
      "previously recorded test outcome is missing: tests.test_login.TestLoginUrlGeneration::test_login_url_generation",
      "previously recorded test outcome is missing: tests.test_login.TestLoginUrlGeneration::test_login_url_generation_with_view",
      "previously recorded test outcome is missing: tests.test_login.TestLoginUrlGeneration::test_login_url_no_next_url",
      "previously recorded test outcome is missing: tests.test_login.TestLoginUrlGeneration::test_make_next_param",
      "previously recorded test outcome is missing: tests.test_login.UnicodeCookieUserIDTestCase::test_remember_me_user_id",
      "previously recorded test outcome is missing: tests.test_login.UnicodeCookieUserIDTestCase::test_remember_me_username",
      "previously recorded test outcome is missing: tests.test_login.UserMixinTestCase::test_default_values",
      "previously recorded test outcome is missing: tests.test_login.UserMixinTestCase::test_equality",
      "previously recorded test outcome is missing: tests.test_login.UserMixinTestCase::test_get_id_from_id_attribute",
      "previously recorded test outcome is missing: tests.test_login.UserMixinTestCase::test_get_id_not_implemented",
      "previously recorded test outcome is missing: tests.test_login.UserMixinTestCase::test_hashable"
    ]
  },
  "oracle": {
    "status": "drifted",
    "drifted": true,
    "targets": [
      {
        "id": "cli-001",
        "passed": 0,
        "total": 1,
        "failing_cases": [
          "exact-command"
        ]
      },
      {
        "id": "cli-002",
        "passed": 0,
        "total": 1,
        "failing_cases": [
          "exact-command"
        ]
      },
      {
        "id": "cli-003",
        "passed": 0,
        "total": 1,
        "failing_cases": [
          "exact-command"
        ]
      },
      {
        "id": "cli-004",
        "passed": 0,
        "total": 1,
        "failing_cases": [
          "exact-command"
        ]
      },
      {
        "id": "cli-005",
        "passed": 0,
        "total": 1,
        "failing_cases": [
          "exact-command"
        ]
      }
    ],
    "errors": []
  },
  "calls": {
    "status": "drifted",
    "recorded": 114,
    "replayed": 114,
    "truncated": false,
    "failing_calls": [
      "flask_login.utils:confirm_login: ImportError",
      "flask_login.utils:confirm_login: ImportError",
      "flask_login.utils:confirm_login: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:expand_login_view: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_fresh: ImportError",
      "flask_login.utils:login_remembered: ImportError",
      "flask_login.utils:login_remembered: ImportError",
      "flask_login.utils:login_remembered: ImportError",
      "flask_login.utils:login_remembered: ImportError",
      "flask_login.utils:login_remembered: ImportError",
      "flask_login.utils:login_remembered: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:login_url: ImportError",
      "flask_login.utils:logout_user: ImportError",
      "flask_login.utils:logout_user: ImportError",
      "flask_login.utils:logout_user: ImportError",
      "flask_login.utils:logout_user: ImportError",
      "flask_login.utils:logout_user: ImportError",
      "flask_login.utils:logout_user: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:make_next_param: ImportError",
      "flask_login.utils:set_login_view: ImportError",
      "flask_login.utils:set_login_view: ImportError"
    ],
    "errors": []
  },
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
