use super::*;
use crate::plan::constraint::{Constraint, has_lower_bound};
use crate::version::number::Number;

fn matches(kind: EcosystemKind, spec: &str, version: &str) -> bool {
    Constraint::parse(kind, spec)
        .unwrap()
        .contains(&Number::parse(kind, version).unwrap())
}

#[test]
fn npm_ranges_follow_node_semver_rules() {
    for (range, version, expected) in [
        ("^1.2", "1.9.0", true),
        ("^1.2", "2.0.0", false),
        ("~1.2", "1.3.0", false),
        ("1.2.x", "1.2.9", true),
        ("1.0 - 2.0", "2.0.9", true),
        ("^1 || >=3 <4", "3.9.0", true),
        (">= 18 < 21", "20.1.0", true),
        ("latest", "19.0.0", true),
    ] {
        assert_eq!(
            matches(EcosystemKind::Node, range, version),
            expected,
            "{range} / {version}"
        );
    }
}

#[test]
fn python_ranges_follow_pep440_and_poetry_rules() {
    for (range, version, expected) in [
        ("[extra]>=1.2,!=1.5; python_version < '3.12'", "1.5", false),
        ("(>=1.2,<2)", "1.9", true),
        ("~=1.4.2", "1.5", false),
        ("^0.2.3", "0.3.0", false),
        ("^0.0.3", "0.0.4", false),
        ("^1.2.3", "1.9", true),
        ("~1.2", "1.3", false),
        ("1.2.*", "1.2.9", true),
        ("1.2", "1.2.0", true),
        ("^1 || ^3", "3.1", true),
        ("^1 || ^3", "2.1", false),
        ("^1.2,!=1.5", "1.5", false),
        ("^1.2,!=1.5", "1.9", true),
        (">=1!1,<1!2", "1!1.5.post1", true),
        ("", "2.0", true),
    ] {
        assert_eq!(
            matches(EcosystemKind::Python, range, version),
            expected,
            "{range} / {version}"
        );
    }
}

#[test]
fn unsupported_sources_and_bad_ranges_fail_explicitly() {
    for spec in [
        "workspace:*",
        "file:../local",
        "npm:other@^1",
        "next",
        "^oops",
    ] {
        assert!(
            Constraint::parse(EcosystemKind::Node, spec).is_err(),
            "{spec}"
        );
    }
    for spec in [
        "@ file:./local",
        "{ path = '../local' }",
        "[unclosed",
        "~=oops",
    ] {
        assert!(
            Constraint::parse(EcosystemKind::Python, spec).is_err(),
            "{spec}"
        );
    }
}

#[test]
fn current_version_inference_distinguishes_lower_bounds_from_unbounded_ranges() {
    for spec in ["^1.0", "~=1.2", ">= 18 < 21", "==1.*", "1.2.x", "^1 || ^3"] {
        assert!(has_lower_bound(spec), "{spec}");
    }
    for spec in [
        "*",
        "latest",
        "<2",
        "< 2",
        "!=1.0",
        "<2 || ^3",
        "[feature2]; python_version >= '3.10'",
    ] {
        assert!(!has_lower_bound(spec), "{spec}");
    }
}
