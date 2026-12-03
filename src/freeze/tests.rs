use std::path::Path;

use super::inventory::snapshot;
use super::junit::parse_junit;
use super::{detect_test_command, output_tail, with_junit_output};

#[test]
fn discovers_npm_test_script_for_node_test_files() {
    let directory = tempfile::tempdir().expect("temporary directory should be available");
    std::fs::write(
        directory.path().join("package.json"),
        r#"{"scripts":{"test":"node --test"}}"#,
    )
    .expect("package manifest should be written");
    std::fs::write(directory.path().join("feature.test.js"), "test('works')\n")
        .expect("test file should be written");
    let files = snapshot(directory.path()).expect("test files should be inventoried");

    assert_eq!(
        detect_test_command(directory.path(), &files).expect("npm test should be detected"),
        "npm test"
    );
}

#[test]
fn records_unavailable_test_commands_and_junit_only_for_pytest() {
    let output = std::process::Command::new("sh")
        .arg("-c")
        .arg("printf 'one\\ntwo\\n'")
        .output()
        .expect("shell should run");
    assert_eq!(output_tail(&output), ["one", "two"]);
    assert_eq!(
        with_junit_output("npm test", Path::new("report.xml")),
        "npm test"
    );
    assert_eq!(parse_junit("<testsuite/>").len(), 0);
}

#[test]
fn excludes_system_virtual_environment_tests_from_the_inventory() {
    let directory = tempfile::tempdir().expect("temporary directory should be available");
    let environment_test = directory
        .path()
        .join(".systemvenv/lib/python/site-packages/test_dependency.py");
    std::fs::create_dir_all(
        environment_test
            .parent()
            .expect("test path should have a parent"),
    )
    .expect("virtual environment should be created");
    std::fs::write(&environment_test, "def test_dependency(): pass\n")
        .expect("dependency test should be written");
    std::fs::write(
        directory.path().join("test_project.py"),
        "def test_project(): pass\n",
    )
    .expect("project test should be written");

    let files = snapshot(directory.path()).expect("test files should be inventoried");

    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "test_project.py");
}

#[test]
fn inventories_node_tests_named_only_by_their_directory() {
    let repo = tempfile::tempdir().unwrap();
    for path in [
        "src/__tests__/render.js",
        "test/routes.js",
        "tests/events.tsx",
        "specs/modal.jsx",
        "src/render.js",
        "src/__tests__/README.md",
        "node_modules/package/__tests__/installed.js",
    ] {
        let file = repo.path().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "test('works', () => { expect(render()).toBe(1) })\n").unwrap();
    }
    let files = snapshot(repo.path()).unwrap();
    assert_eq!(
        files
            .iter()
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>(),
        [
            "specs/modal.jsx",
            "src/__tests__/render.js",
            "test/routes.js",
            "tests/events.tsx",
        ]
    );
    assert!(
        files
            .iter()
            .all(|file| file.test_functions == 1 && file.assertions == 1)
    );
}

#[test]
fn inventories_yarn_project_tests_without_installed_dependency_tests() {
    let repo = tempfile::tempdir().unwrap();
    for path in [
        ".yarn/unplugged/dependency/tests/installed.js",
        ".yarn/cache/tests/downloaded.js",
        ".yarn/plugins/tests/plugin.js",
        "packages/app/.yarn/unplugged/dependency/tests/installed.js",
        "src/cache/tests/project.js",
        "test/project.js",
    ] {
        let file = repo.path().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "test('works', () => { assert.ok(true) })\n").unwrap();
    }
    let files = snapshot(repo.path()).unwrap();
    assert_eq!(
        files
            .iter()
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>(),
        [
            ".yarn/plugins/tests/plugin.js",
            "src/cache/tests/project.js",
            "test/project.js",
        ]
    );
    assert!(files.iter().all(|file| file.test_functions == 1));
}

#[test]
fn inventories_ava_assertions_and_external_snapshots() {
    let repo = tempfile::tempdir().unwrap();
    let tests = repo.path().join("tests");
    std::fs::create_dir_all(tests.join("snapshots")).unwrap();
    std::fs::write(
        tests.join("main.js"),
        "import test from 'ava';\ntest('render', t => {\n t.snapshot(render());\n t.is(width(), 4);\n t.deepEqual(data(), [1, 2]);\n t.assert(valid());\n t.assert (ready());\n});\n",
    )
    .unwrap();
    std::fs::write(tests.join("snapshots/main.js.snap"), [0, 255, 1]).unwrap();
    std::fs::write(tests.join("snapshots/main.js.md"), "# render\nbox\n").unwrap();
    let files = snapshot(repo.path()).unwrap();
    assert_eq!(files.len(), 3);
    let main = files
        .iter()
        .find(|file| file.path == "tests/main.js")
        .unwrap();
    assert_eq!(main.test_functions, 1);
    assert_eq!(main.assertions, 5);
    assert!(files.iter().skip(1).all(|file| file.test_functions == 0));
}
