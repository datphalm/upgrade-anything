use std::fs;

use super::{python_distribution_without_top_level, python_rung};
use crate::scan::run;

#[test]
fn printed_package_imports_and_attribute_lookups_do_not_corrupt_scan_results() {
    let directory = python_distribution_without_top_level();
    fs::write(
        directory.path().join("actual_parser/__init__.py"),
        "print('loading parser')\nretained = 1\ndef __getattr__(name):\n    print('looking up ' + name)\n    raise AttributeError(name)\n",
    )
    .unwrap();

    let report = run(directory.path(), &python_rung()).unwrap();

    assert_eq!(report.detected_version.as_deref(), Some("1.0.0"));
    assert_eq!(report.coverage.uses, 3);
    assert_eq!(report.coverage.resolved, 3);
    assert_eq!(report.coverage.unresolved, 0);
    assert_eq!(report.at_risk.len(), 1, "{report:?}");
    assert_eq!(report.at_risk[0].symbol, "removed");
}

#[test]
fn an_unimportable_wheel_module_does_not_hide_other_modules_available_symbols() {
    let directory = python_distribution_without_top_level();
    fs::write(
        directory.path().join("parser_plugin.py"),
        "raise ImportError('optional plugin dependency is unavailable')\n",
    )
    .unwrap();

    let report = run(directory.path(), &python_rung()).unwrap();

    assert_eq!(report.detected_version.as_deref(), Some("1.0.0"));
    assert_eq!(report.coverage.uses, 3);
    assert_eq!(report.coverage.resolved, 2);
    assert_eq!(report.coverage.unresolved, 1);
    assert_eq!(report.at_risk.len(), 1, "{report:?}");
    assert_eq!(report.at_risk[0].symbol, "removed");
    assert_eq!(report.uses[2].module, "parser_plugin");
    assert_eq!(report.uses[2].status, "unresolved");
}
