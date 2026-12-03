use super::*;

#[test]
fn only_resolves_selected_packages_and_understands_scoped_names() {
    let mut source = FakeSource::default();
    source.add(
        node_query("@scope/widget"),
        &["1.0.0", "2.0.0", "3.0.0"],
        &[],
    );
    let inv = node_inventory(&[("unused", "file:../local"), ("@scope/widget", "^1")]);
    let plan = build(
        inv,
        Some(" @scope/widget "),
        Some("@scope/widget@2"),
        &mut source,
    )
    .unwrap();
    assert_eq!(ids(&plan), ["@scope/widget@2"]);
    assert_eq!(source.calls, [node_query("@scope/widget")]);
    assert_eq!(plan.inventory.ecosystems[0].packages.len(), 2);
}

#[test]
fn targeting_one_package_leaves_other_selected_ladders_unbounded() {
    let mut source = FakeSource::default();
    for name in ["a", "b"] {
        source.add(node_query(name), &["1.0.0", "2.0.0", "3.0.0"], &[]);
    }
    let plan = build(
        node_inventory(&[("a", "^1"), ("b", "^1")]),
        None,
        Some("a@2"),
        &mut source,
    )
    .unwrap();
    assert_eq!(ids(&plan), ["a@2", "b@2", "b@3"]);
}

#[test]
fn bad_selectors_and_ambiguous_targets_fail_before_resolving_versions() {
    let mut source = FakeSource::default();
    for (only, to) in [
        (Some("unknown"), None),
        (Some(""), None),
        (Some("a,"), None),
        (None, Some("a")),
        (None, Some("a@")),
        (Some("a"), Some("b@2")),
    ] {
        assert!(
            build(
                node_inventory(&[("a", "^1"), ("b", "^1")]),
                only,
                to,
                &mut source
            )
            .is_err()
        );
    }
    assert!(source.calls.is_empty());
}

#[test]
fn same_name_packages_across_ecosystems_have_distinct_ids() {
    let mut source = FakeSource::default();
    source.add(node_query("shared"), &["1.0.0", "2.0.0"], &[]);
    source.add(
        VersionQuery::package(EcosystemKind::Python, "shared"),
        &["1.0", "2.0"],
        &[],
    );
    let make_inventory = || {
        inventory(vec![
            project(EcosystemKind::Node, &[("shared", "^1")], None),
            project(EcosystemKind::Python, &[("shared", ">=1,<2")], None),
        ])
    };
    let plan = build(make_inventory(), None, None, &mut source).unwrap();
    assert_eq!(ids(&plan), ["node/shared@2", "python/shared@2"]);
    for rung in &plan.rungs {
        crate::state::runs::validate_rung_id(&rung.id).unwrap();
    }
    assert!(build(make_inventory(), None, Some("shared@2"), &mut source).is_err());
    let plan = build(
        make_inventory(),
        Some("python:shared"),
        Some("python:shared@2"),
        &mut source,
    )
    .unwrap();
    assert_eq!(plan.rungs.len(), 1);
    assert_eq!(ids(&plan), ["python/shared@2"]);
    assert_eq!(plan.rungs[0].query.ecosystem, EcosystemKind::Python);
}

#[test]
fn package_and_runtime_name_collisions_can_be_selected_separately() {
    let mut source = FakeSource::default();
    source.add(
        VersionQuery::package(EcosystemKind::Python, "python"),
        &["1.0", "2.0"],
        &[],
    );
    source.add(
        VersionQuery::runtime(EcosystemKind::Python),
        &["3.10.0", "3.11.0"],
        &[],
    );
    let make_inventory = || {
        inventory(vec![project(
            EcosystemKind::Python,
            &[("python", "==1.0")],
            Some(">=3.10"),
        )])
    };
    let plan = build(
        make_inventory(),
        Some("python:python"),
        Some("python:python@2"),
        &mut source,
    )
    .unwrap();
    assert_eq!(ids(&plan), ["python/python@2"]);
    let plan = build(
        make_inventory(),
        Some("runtime:python"),
        Some("runtime:python@3.11"),
        &mut source,
    )
    .unwrap();
    assert_eq!(ids(&plan), ["python@3.11"]);
    assert!(build(make_inventory(), None, Some("python@3.11"), &mut source).is_err());
}

#[test]
fn all_selected_constraints_are_validated_before_calling_any_source() {
    let mut source = FakeSource::default();
    let error = build(
        node_inventory(&[("a", "^1"), ("z", "file:../local")]),
        None,
        None,
        &mut source,
    )
    .unwrap_err();
    assert!(format!("{error:#}").contains("constraint file:../local"));
    assert!(source.calls.is_empty());
}

#[test]
fn empty_projects_produce_an_empty_schema_tagged_plan_without_source_calls() {
    let mut source = FakeSource::default();
    let plan = build(inventory(vec![]), None, None, &mut source).unwrap();
    assert!(plan.rungs.is_empty());
    assert!(source.calls.is_empty());
    assert_eq!(
        table(&plan),
        "No upgrades planned: no pyproject.toml, requirements*.txt, setup.py, setup.cfg or package.json was found here.\n"
    );
}
