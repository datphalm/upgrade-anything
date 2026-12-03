use crate::ecosystem::{EcosystemKind, Inventory};
use crate::plan::{Plan, Rung, StartingVersion};
use crate::version::{SubjectKind, VersionQuery};

use super::{selected_rungs, target::Selector};

#[test]
fn selected_rungs_accept_a_major_shorthand_resolved_to_a_full_release() {
    let query = VersionQuery {
        ecosystem: EcosystemKind::Node,
        kind: SubjectKind::Package,
        name: "express".to_owned(),
    };
    let plan = Plan {
        schema: "upgrade-anything/plan@1".to_owned(),
        inventory: Inventory {
            schema: "upgrade-anything/inventory@1".to_owned(),
            ecosystems: Vec::new(),
        },
        starting_versions: vec![StartingVersion {
            query: query.clone(),
            specs: vec!["^4".to_owned()],
            version: "4.21.2".to_owned(),
        }],
        rungs: vec![Rung {
            id: "express@5".to_owned(),
            query: query.clone(),
            from: "4.21.2".to_owned(),
            to: "5.1.0".to_owned(),
            release_notes_url: None,
        }],
    };
    let selector = Selector {
        only: "node:express".to_owned(),
        to: "node:express@5".to_owned(),
        display: "express@5".to_owned(),
        version: "5".to_owned(),
        query,
    };

    let rungs = selected_rungs(&plan, &selector).unwrap();

    assert_eq!(rungs.len(), 1);
    assert_eq!(rungs[0].id, "express@5");
    assert_eq!(rungs[0].to, "5.1.0");
}

#[test]
fn selected_rungs_reject_a_plan_without_the_requested_package() {
    let plan: Plan = serde_json::from_value(serde_json::json!({
        "schema": "upgrade-anything/plan@1",
        "inventory": {"schema": "upgrade-anything/inventory@1", "ecosystems": []},
        "starting_versions": [],
        "rungs": []
    }))
    .unwrap();
    let selector = Selector {
        only: "node:express".to_owned(),
        to: "node:express@5".to_owned(),
        display: "express@5".to_owned(),
        version: "5".to_owned(),
        query: VersionQuery::package(EcosystemKind::Node, "express"),
    };

    let error = selected_rungs(&plan, &selector).unwrap_err();

    assert!(error.to_string().contains("missing from the plan"));
}
