use std::fs;
use std::path::Path;

use super::{
    bump_manifest, bump_node_package, bump_node_runtime, bump_python_package, bump_python_runtime,
    python_requirement_name, replace_python_requirement, replace_requirement_line, safe_manifest,
};
use crate::ecosystem::{EcosystemInventory, EcosystemKind, Inventory, Package};
use crate::plan::{Plan, Rung};
use crate::version::VersionQuery;

#[test]
fn python_version_replacement_preserves_extras_markers_and_comments() {
    assert_eq!(
        replace_python_requirement("sample_pkg[feature]>=1; python_version >= '3.10'", "2.0"),
        "sample_pkg[feature]==2.0; python_version >= '3.10'"
    );
    assert_eq!(
        replace_requirement_line("sample-pkg>=1 # pinned locally", "sample-pkg", "2.0"),
        "sample-pkg==2.0 # pinned locally"
    );
    assert_eq!(
        python_requirement_name("sample_pkg>=1"),
        Some("sample-pkg".to_owned())
    );
}

#[test]
fn manifest_paths_cannot_escape_the_worktree() {
    let directory = tempfile::tempdir().expect("worktree should be created");
    assert!(safe_manifest(directory.path(), Path::new("../../outside")).is_err());
}

#[test]
fn python_package_bumps_preserve_other_manifest_bytes_and_comments() {
    for (section, content, before, after) in [
        (
            "project.dependencies",
            "# keep header\n[project]\nname = 'sample'\ndependencies = [\n  \"other>=1\", # keep dependency\n  \"pydantic[email]>=1.8,<2; python_version >= '3.8'\", # keep marker\n]\n\n[tool.pytest.ini_options]\naddopts = '-q' # keep test config\n",
            "pydantic[email]>=1.8,<2; python_version >= '3.8'",
            "pydantic[email]==2.12.5; python_version >= '3.8'",
        ),
        (
            "tool.poetry.dependencies",
            "# keep header\n[tool.poetry.dependencies]\npython = '^3.7'\nPydantic = \"^1.9.0\" # keep comment\nother = '^1.9.0'\n",
            "Pydantic = \"^1.9.0\"",
            "Pydantic = \"==2.12.5\"",
        ),
        (
            "tool.poetry.dependencies",
            "# keep header\n[tool.poetry.dependencies]\npydantic = { version = \"^1.9.0\", extras = ['email'], optional = true } # keep extras\nother = '^1.9.0'\n",
            "version = \"^1.9.0\"",
            "version = \"==2.12.5\"",
        ),
        (
            "tool.poetry.dependencies",
            "[tool.poetry.dependencies.pydantic]\n# keep version explanation\nversion = \"^1.9.0\" # keep inline comment\nextras = ['email']\n",
            "version = \"^1.9.0\"",
            "version = \"==2.12.5\"",
        ),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let manifest = directory.path().join("pyproject.toml");
        fs::write(&manifest, content).unwrap();
        let package = Package {
            name: "pydantic".to_owned(),
            spec: ">=1,<2".to_owned(),
            manifest: "pyproject.toml".into(),
            section: section.to_owned(),
        };
        bump_python_package(&manifest, &package, "pydantic", "2.12.5").unwrap();
        assert_eq!(
            fs::read_to_string(manifest).unwrap(),
            content.replace(before, after)
        );
    }
}

#[test]
fn python_package_bump_updates_every_manifest_declaration() {
    let directory = tempfile::tempdir().unwrap();
    let pyproject = directory.path().join("pyproject.toml");
    let requirements = directory.path().join("requirements_test_min.txt");
    fs::write(
        &pyproject,
        "[project]\nname = 'sample'\ndependencies = [\"astroid>=2.15.8,<=2.17.0-dev0\"]\n",
    )
    .unwrap();
    fs::write(&requirements, "astroid==2.15.8\npytest==7.4.4\n").unwrap();
    let plan = Plan {
        schema: "upgrade-anything/plan@1".to_owned(),
        inventory: Inventory {
            schema: "upgrade-anything/inventory@1".to_owned(),
            ecosystems: vec![EcosystemInventory {
                ecosystem: EcosystemKind::Python,
                packages: vec![
                    Package {
                        name: "astroid".to_owned(),
                        spec: "==2.15.8".to_owned(),
                        manifest: "requirements_test_min.txt".into(),
                        section: "requirements".to_owned(),
                    },
                    Package {
                        name: "astroid".to_owned(),
                        spec: ">=2.15.8,<=2.17.0-dev0".to_owned(),
                        manifest: "pyproject.toml".into(),
                        section: "project.dependencies".to_owned(),
                    },
                ],
                runtime: None,
                lockfile: None,
            }],
        },
        starting_versions: Vec::new(),
        rungs: Vec::new(),
    };
    let rung = Rung {
        id: "astroid@3".to_owned(),
        query: VersionQuery::package(EcosystemKind::Python, "astroid"),
        from: "2.15.8".to_owned(),
        to: "3.3.11".to_owned(),
        release_notes_url: None,
    };

    bump_manifest(directory.path(), &plan, &rung).unwrap();

    assert_eq!(
        fs::read_to_string(pyproject).unwrap(),
        "[project]\nname = 'sample'\ndependencies = [\"astroid==3.3.11\"]\n"
    );
    assert_eq!(
        fs::read_to_string(requirements).unwrap(),
        "astroid==3.3.11\npytest==7.4.4\n"
    );
}

#[test]
fn python_runtime_bumps_preserve_other_manifest_bytes_and_comments() {
    for (field, content, before, after) in [
        (
            "project.requires-python",
            "# keep header\n[project]\nname = 'sample'\nrequires-python = \">=3.10\" # supported runtimes\ndependencies = ['pydantic<2']\n",
            "requires-python = \">=3.10\"",
            "requires-python = \"==3.12.9\"",
        ),
        (
            "tool.poetry.dependencies.python",
            "[tool.poetry.dependencies]\npython = \"^3.10\" # supported runtimes\npydantic = '^1.9.0'\n",
            "python = \"^3.10\"",
            "python = \"==3.12.9\"",
        ),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let manifest = directory.path().join("pyproject.toml");
        fs::write(&manifest, content).unwrap();
        bump_python_runtime(&manifest, field, "3.12.9").unwrap();
        assert_eq!(
            fs::read_to_string(manifest).unwrap(),
            content.replace(before, after)
        );
    }
}

#[test]
fn node_package_bumps_preserve_every_unrelated_manifest_byte() {
    for (section, content, before) in [
        (
            "dependencies",
            "{\r\n\t\"description\": \"café { \\\"meow\\\": \\\"^9\\\" }\",\r\n\t\"metadata\": [{\"dependencies\": {\"meow\": \"^9\"}}, true, null, 1e2],\r\n\t\"dependencies\": { \"other\": \"^9\", \"m\\u0065ow\" : \"^9.0.0\" },\r\n\t\"scripts\": {\"test\": \"xo && ava\"}\r\n}",
            "\"^9.0.0\"",
        ),
        (
            "devDependencies",
            "{\"devDependencies\":{\"@scope/pkg\":\"^9.0.0\"},\"dependencies\":{\"@scope/pkg\":\"^9\"},\"scripts\":{\"test\":\"node --test\"}}\n\n",
            "\"^9.0.0\"",
        ),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let manifest = directory.path().join("package.json");
        fs::write(&manifest, content).unwrap();
        let package = Package {
            name: if section == "dependencies" {
                "meow"
            } else {
                "@scope/pkg"
            }
            .to_owned(),
            spec: "^9.0.0".to_owned(),
            manifest: "package.json".into(),
            section: section.to_owned(),
        };
        bump_node_package(&manifest, &package, "10.1.5").unwrap();
        assert_eq!(
            fs::read_to_string(&manifest).unwrap(),
            content.replace(before, "\"10.1.5\"")
        );
    }
}

#[test]
fn node_runtime_bumps_preserve_every_unrelated_manifest_byte() {
    let content = "{\n\t\"metadata\": {\"engines\": {\"node\": \">=18\"}},\n\t\"engines\" : { \"npm\": \">=8\", \"node\" : \">=18.0.0\" },\n\t\"scripts\": {\"test\": \"npm run check\"}\n}\n";
    let directory = tempfile::tempdir().unwrap();
    let manifest = directory.path().join("package.json");
    fs::write(&manifest, content).unwrap();
    bump_node_runtime(&manifest, "engines.node", "20.19.0").unwrap();
    assert_eq!(
        fs::read_to_string(manifest).unwrap(),
        content.replace("\">=18.0.0\"", "\"20.19.0\"")
    );
}

#[test]
fn node_manifest_bumps_reject_missing_nonstring_and_ambiguous_fields_without_writes() {
    for content in [
        "{\"engines\":{\"npm\":\"9\"}}",
        "{\"engines\":{\"node\":20}}",
        "{\"engines\":{\"node\":\"18\",\"n\\u006fde\":\"19\"}}",
        "{\"engines\":{\"node\":\"18\"},\"engines\":{\"node\":\"19\"}}",
        "{\"engines\":{\"node\":\"18\"}} trailing",
    ] {
        let directory = tempfile::tempdir().unwrap();
        let manifest = directory.path().join("package.json");
        fs::write(&manifest, content).unwrap();
        assert!(bump_node_runtime(&manifest, "engines.node", "20.19.0").is_err());
        assert_eq!(fs::read_to_string(manifest).unwrap(), content);
    }
}
