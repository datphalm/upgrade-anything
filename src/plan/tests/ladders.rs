use super::*;

#[test]
fn ladders_take_latest_release_of_each_major_with_chained_from_versions() {
    let mut source = FakeSource::default();
    source.add(
        node_query("react"),
        &["3.0.0-rc.1", "2.1.0", "1.0.0", "3.0.0", "2.9.0", "1.9.0"],
        &[],
    );
    let plan = build(
        node_inventory(&[("react", "^1.0")]),
        None,
        None,
        &mut source,
    )
    .unwrap();
    assert_eq!(plan.schema, "upgrade-anything/plan@1");
    assert_eq!(ids(&plan), ["react@2", "react@3"]);
    assert_eq!(
        (&*plan.rungs[0].from, &*plan.rungs[0].to),
        ("1.9.0", "2.9.0")
    );
    assert_eq!(plan.rungs[1].from, "2.9.0");
    assert_eq!(
        plan.rungs[1].release_notes_url.as_deref(),
        Some("https://example.org/react/changes")
    );
    assert_eq!(plan.starting_versions[0].specs, ["^1.0"]);
}

#[test]
fn exact_pins_get_a_same_major_update_and_unpinned_packages_start_at_latest() {
    let mut source = FakeSource::default();
    source.add(node_query("lib"), &["1.0.0", "1.10.0", "2.0.0"], &[]);
    let plan = build(node_inventory(&[("lib", "1.0.0")]), None, None, &mut source).unwrap();
    assert_eq!(ids(&plan), ["lib@1", "lib@2"]);
    for spec in ["*", "latest"] {
        let plan = build(node_inventory(&[("lib", spec)]), None, None, &mut source).unwrap();
        assert!(plan.rungs.is_empty());
        assert_eq!(plan.starting_versions[0].version, "2.0.0");
    }
}

#[test]
fn target_major_minor_and_exact_version_bound_the_last_rung() {
    let mut source = FakeSource::default();
    source.add(
        node_query("lib"),
        &["1.0.0", "2.1.0", "2.1.3", "2.9.0", "3.0.0"],
        &[],
    );
    for (target, expected) in [
        ("lib@2", "2.9.0"),
        ("lib@2.1", "2.1.3"),
        ("lib@2.1.0", "2.1.0"),
    ] {
        let plan = build(
            node_inventory(&[("lib", "1.0.0")]),
            None,
            Some(target),
            &mut source,
        )
        .unwrap();
        assert_eq!(ids(&plan), ["lib@2"]);
        assert_eq!(plan.rungs[0].to, expected);
    }
}

#[test]
fn unavailable_prerelease_and_downgrade_targets_are_errors() {
    let mut source = FakeSource::default();
    source.add(node_query("lib"), &["1.0.0", "2.0.0", "3.0.0-rc.1"], &[]);
    for target in ["lib@1", "lib@3", "lib@3.0.0-rc.1", "lib@2.0.1", "lib@nope"] {
        assert!(
            build(
                node_inventory(&[("lib", "2.0.0")]),
                None,
                Some(target),
                &mut source
            )
            .is_err(),
            "{target}"
        );
    }
    assert!(build(node_inventory(&[("lib", "9.0.0")]), None, None, &mut source).is_err());
}

#[test]
fn python_supports_posts_epochs_and_canonical_package_names() {
    let mut source = FakeSource::default();
    let query = VersionQuery::package(EcosystemKind::Python, "my-lib");
    source.add(
        query,
        &["1.0", "1.9", "1.9.post1", "2.0", "1!1.0", "2.0rc1"],
        &[],
    );
    let inv = inventory(vec![project(
        EcosystemKind::Python,
        &[("My_Lib", "==1.0")],
        None,
    )]);
    let plan = build(inv, None, None, &mut source).unwrap();
    assert_eq!(ids(&plan), ["my-lib@1", "my-lib@2", "my-lib@1!1"]);
    assert_eq!(plan.rungs[0].to, "1.9.post1");
}

#[test]
fn runtime_ladders_are_first_and_use_python_minors_and_actual_node_lts_majors() {
    let mut source = FakeSource::default();
    source.add(node_query("lib"), &["1.0.0", "2.0.0"], &[]);
    let node = VersionQuery::runtime(EcosystemKind::Node);
    source.add(
        node.clone(),
        &["18.0.0", "18.20.0", "19.0.0", "20.10.0", "22.1.0", "23.0.0"],
        &[],
    );
    source.catalogs.get_mut(&node).unwrap().lts_majors = vec![18, 20, 22];
    source.add(
        VersionQuery::runtime(EcosystemKind::Python),
        &["3.9.0", "3.9.20", "3.10.0", "3.10.14", "3.11.9", "3.12.2"],
        &[],
    );
    let inv = inventory(vec![
        project(EcosystemKind::Python, &[], Some(">=3.9")),
        project(EcosystemKind::Node, &[("lib", "^1")], Some(">=18")),
    ]);
    let plan = build(inv, None, None, &mut source).unwrap();
    assert_eq!(
        ids(&plan),
        [
            "node@20",
            "node@22",
            "python@3.10",
            "python@3.11",
            "python@3.12",
            "lib@2"
        ]
    );
    assert_eq!(plan.rungs[0].from, "18.20.0");
    assert_eq!(plan.rungs[2].to, "3.10.14");
    assert_eq!(
        plan.rungs[2].release_notes_url.as_deref(),
        Some("https://docs.python.org/3/whatsnew/3.10.html")
    );
}

#[test]
fn runtime_targets_cap_versions_and_reject_non_lts_node() {
    let mut source = FakeSource::default();
    let query = VersionQuery::runtime(EcosystemKind::Node);
    source.add(
        query.clone(),
        &["18.0.0", "19.0.0", "20.0.0", "22.0.0"],
        &[],
    );
    source.catalogs.get_mut(&query).unwrap().lts_majors = vec![18, 20, 22];
    let make_inventory = || inventory(vec![project(EcosystemKind::Node, &[], Some("18"))]);
    let plan = build(make_inventory(), None, Some("node@20"), &mut source).unwrap();
    assert_eq!(ids(&plan), ["node@20"]);
    assert!(build(make_inventory(), None, Some("node@19"), &mut source).is_err());
}

#[test]
fn packages_with_fewest_dependents_come_first_with_deterministic_ties() {
    let mut source = FakeSource::default();
    for (name, dependencies) in [
        ("base", vec![]),
        ("helper", vec!["base"]),
        ("app", vec!["base", "helper"]),
        ("zeta", vec![]),
    ] {
        source.add(node_query(name), &["1.0.0", "2.0.0"], &dependencies);
    }
    let make_inventory = || {
        node_inventory(&[
            ("zeta", "^1"),
            ("helper", "^1"),
            ("base", "^1"),
            ("app", "^1"),
        ])
    };
    let plan = build(make_inventory(), None, None, &mut source).unwrap();
    assert_eq!(ids(&plan), ["app@2", "zeta@2", "helper@2", "base@2"]);
    assert_eq!(
        plan,
        build(make_inventory(), None, None, &mut source).unwrap()
    );
    assert!(table(&plan).contains("RUNG"));
}

#[test]
fn duplicate_declarations_are_intersected_and_ladders_are_not_duplicated() {
    let mut source = FakeSource::default();
    source.add(node_query("lib"), &["1.0.0", "1.5.0", "2.0.0"], &[]);
    let plan = build(
        node_inventory(&[("lib", "^1"), ("lib", ">=1.5 <2")]),
        None,
        None,
        &mut source,
    )
    .unwrap();
    assert_eq!(source.calls.len(), 1);
    assert_eq!(ids(&plan), ["lib@2"]);
    assert_eq!(plan.rungs[0].from, "1.5.0");
    assert!(
        build(
            node_inventory(&[("lib", "^1"), ("lib", "^2")]),
            None,
            None,
            &mut source
        )
        .is_err()
    );
}
