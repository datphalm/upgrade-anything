use std::path::Path;

use serde_json::Value;

const COMMAND: &str = include_str!("../integrations/claude-code/skills/upgrade/SKILL.md");

#[test]
fn claude_plugin_bundles_a_self_contained_user_invoked_command() {
    let manifest: Value = serde_json::from_str(include_str!(
        "../integrations/claude-code/.claude-plugin/plugin.json"
    ))
    .unwrap();
    assert_eq!(manifest["name"], "upgrade-anything");
    assert_eq!(manifest["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(manifest["license"], env!("CARGO_PKG_LICENSE"));
    let frontmatter = COMMAND
        .strip_prefix("---\n")
        .unwrap()
        .split_once("\n---\n")
        .unwrap()
        .0;
    assert!(frontmatter.lines().any(|line| line == "name: upgrade"));
    assert!(
        frontmatter
            .lines()
            .any(|line| line == "argument-hint: <package>@<version>")
    );
    assert!(
        frontmatter
            .lines()
            .any(|line| line == "disable-model-invocation: true")
    );
    assert!(COMMAND.contains("$ARGUMENTS"));
    assert!(COMMAND.contains("quote it as one\nshell argument"));
    assert!(!manifest.as_object().unwrap().contains_key("hooks"));
    assert!(!COMMAND.contains("!`"));
}

#[test]
fn marketplace_lists_the_plugin_and_its_icon_exists() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let marketplace: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join(".claude-plugin/marketplace.json")).unwrap(),
    )
    .unwrap();
    let entry = &marketplace["plugins"][0];
    assert_eq!(entry["name"], "upgrade-anything");
    let plugin = root.join(entry["source"].as_str().unwrap());
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(plugin.join(".claude-plugin/plugin.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(manifest["name"], entry["name"]);
    assert!(plugin.join(manifest["icon"].as_str().unwrap()).is_file());
}

#[test]
fn plugin_and_shared_skill_preserve_the_worktree_and_verdict_contract() {
    for instructions in [COMMAND, include_str!("../src/setup/SKILL.md")] {
        let normalized = instructions
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        for required in [
            "up <package>@<version> --rounds 0",
            "TASK.md",
            "upgrade-anything status --json",
            ".upgrade/RULES.md",
            "repair only inside",
            "gate --worktree <reported-worktree> --json",
            "go --resume --rung <id>",
            "verified",
            "cheated",
            "regression",
            "needs-review",
            "unverified",
            "pre-existing-failure",
        ] {
            assert!(normalized.contains(required), "missing {required}");
        }
    }
}

#[test]
fn source_package_has_all_three_client_guides_and_recorded_protocol_fixtures() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in [
        "integrations/claude-code/README.md",
        "integrations/codex/README.md",
        "integrations/opencode/README.md",
        "docs/integrations.md",
        "tests/fixtures/mcp/session.jsonl",
        "tests/fixtures/mcp/errors.jsonl",
    ] {
        assert!(
            root.join(file).is_file(),
            "source package is missing {file}"
        );
    }
}
