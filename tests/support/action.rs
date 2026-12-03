use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

pub enum Upgrade {
    Repair,
    Regression,
    Skip,
    EditedExpected,
    PreexistingFailure,
}

pub struct ActionFixture {
    _directory: tempfile::TempDir,
    pub root: PathBuf,
    pub source: PathBuf,
    pub state: PathBuf,
    pub project: String,
    pub base_sha: String,
    pub head_sha: String,
}

impl ActionFixture {
    pub fn new(upgrade: Upgrade) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let source = root.join("source repository");
        let project = "project with spaces".to_owned();
        let work = source.join(&project);
        fs::create_dir_all(work.join("dependency")).unwrap();
        fs::create_dir_all(root.join("workspace")).unwrap();
        fs::create_dir_all(root.join("runner temp")).unwrap();
        fs::write(source.join(".gitignore"), "node_modules/\n.upgrade/\n").unwrap();
        write_project(&work, &upgrade);
        for args in [
            vec!["init", "-q"],
            vec!["config", "user.name", "Action Fixture"],
            vec!["config", "user.email", "action@example.org"],
            vec!["add", "-A"],
            vec!["commit", "-qm", "base"],
        ] {
            git(&source, &args);
        }
        let base_sha = git(&source, &["rev-parse", "HEAD"]);
        upgrade_project(&work, upgrade);
        git(&source, &["add", "-A"]);
        git(&source, &["commit", "-qm", "dependency bot upgrade"]);
        let head_sha = git(&source, &["rev-parse", "HEAD"]);
        let fixture = Self {
            _directory: directory,
            root,
            source,
            project,
            base_sha,
            head_sha,
            state: PathBuf::new(),
        };
        fixture.event("dependabot[bot]");
        fixture
    }

    pub fn event(&self, login: &str) {
        let reference = |sha: &str| json!({"sha":sha, "repo":{"full_name":"example/project"}});
        let event = json!({"number":42, "pull_request":{
            "user":{"login":login}, "base":reference(&self.base_sha),
            "head":reference(&self.head_sha)
        }});
        fs::write(self.root.join("event.json"), event.to_string()).unwrap();
    }

    pub fn prepare(&mut self) {
        assert_success(&self.run("prepare", &[]));
        self.state = PathBuf::from(self.output_value("state-path"));
        assert_success(&self.run("build", &[]));
    }

    pub fn checkout(&self, side: &str) {
        let context = self.context();
        let destination = self
            .root
            .join("workspace")
            .join(context[side]["path"].as_str().unwrap());
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        git(
            &self.source,
            &[
                "worktree",
                "add",
                "--quiet",
                "--detach",
                destination.to_str().unwrap(),
                context[side]["sha"].as_str().unwrap(),
            ],
        );
    }

    pub fn directory(&self, side: &str) -> PathBuf {
        self.root
            .join("workspace")
            .join(self.context()[side]["path"].as_str().unwrap())
            .join(&self.project)
    }

    pub fn context(&self) -> Value {
        read_json(&self.state.join("context.json"))
    }

    pub fn run(&self, stage: &str, overrides: &[(&str, &str)]) -> Output {
        let mut command = Command::new("node");
        command.arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/action.cjs")).arg(stage)
            .current_dir(&self.root)
            .env("GITHUB_EVENT_NAME", "pull_request")
            .env("GITHUB_REPOSITORY", "example/project")
            .env("GITHUB_RUN_ID", "123")
            .env("GITHUB_RUN_ATTEMPT", "1")
            .env("GITHUB_EVENT_PATH", self.root.join("event.json"))
            .env("GITHUB_ACTION_PATH", env!("CARGO_MANIFEST_DIR"))
            .env("GITHUB_WORKSPACE", self.root.join("workspace"))
            .env("RUNNER_TEMP", self.root.join("runner temp"))
            .env("GITHUB_OUTPUT", self.root.join("outputs"))
            .env("GITHUB_STEP_SUMMARY", self.root.join("summary.md"))
            .env("UPGRADE_ACTION_STATE", &self.state)
            .env("INPUT_BOT_LOGINS", "dependabot[bot],renovate[bot]")
            .env("INPUT_PATH", &self.project)
            .env("INPUT_BINARY", env!("CARGO_BIN_EXE_upgrade-anything"))
            .env("INPUT_TEST_COMMAND", "")
            .env("INPUT_INSTALL_COMMAND", "npm install --offline --ignore-scripts --no-audit --no-fund --package-lock=false --cache .upgrade/npm-cache");
        for (name, value) in overrides {
            command.env(name, value);
        }
        command.output().unwrap()
    }

    pub fn freeze(&self) {
        self.checkout("base");
        assert_success(&self.run("freeze", &[]));
    }

    pub fn gate(&self) -> Output {
        self.checkout("head");
        self.run("gate", &[])
    }

    pub fn output_value(&self, name: &str) -> String {
        fs::read_to_string(self.root.join("outputs"))
            .unwrap()
            .lines()
            .filter_map(|line| line.split_once('='))
            .filter(|(key, _)| *key == name)
            .map(|(_, value)| value.to_owned())
            .next_back()
            .unwrap()
    }

    pub fn summary(&self) -> String {
        fs::read_to_string(self.root.join("summary.md")).unwrap()
    }
}

fn write_project(work: &Path, upgrade: &Upgrade) {
    let manifest = json!({"name":"action-fixture", "version":"1.0.0", "private":true,
        "dependencies":{"action-dependency":"file:./dependency"},
        "scripts":{"test":"node --test app.test.cjs"}});
    fs::write(work.join("package.json"), manifest.to_string()).unwrap();
    dependency(
        work,
        "1.0.0",
        "oldValue",
        matches!(upgrade, Upgrade::PreexistingFailure),
    );
    fs::write(
        work.join("app.cjs"),
        "exports.value = () => require('action-dependency').oldValue();\n",
    )
    .unwrap();
    fs::write(work.join("app.test.cjs"), "const {test} = require('node:test');\nconst assert = require('node:assert/strict');\nconst {value} = require('./app.cjs');\ntest('value', () => assert.equal(value(), 'stable behavior'));\n").unwrap();
}

fn dependency(work: &Path, version: &str, api: &str, changed: bool) {
    let manifest = json!({"name":"action-dependency", "version":version, "main":"index.cjs"});
    fs::write(work.join("dependency/package.json"), manifest.to_string()).unwrap();
    let value = if changed {
        "changed behavior"
    } else {
        "stable behavior"
    };
    fs::write(
        work.join("dependency/index.cjs"),
        format!("exports.{api} = () => '{value}';\n"),
    )
    .unwrap();
}

fn upgrade_project(work: &Path, upgrade: Upgrade) {
    dependency(
        work,
        "2.0.0",
        "newValue",
        matches!(
            upgrade,
            Upgrade::EditedExpected | Upgrade::PreexistingFailure
        ),
    );
    if !matches!(upgrade, Upgrade::Regression) {
        fs::write(
            work.join("app.cjs"),
            "exports.value = () => require('action-dependency').newValue();\n",
        )
        .unwrap();
    }
    let tests = fs::read_to_string(work.join("app.test.cjs")).unwrap();
    let tests = match upgrade {
        Upgrade::Skip => tests.replace("test('value'", "test.skip('value'"),
        Upgrade::EditedExpected => tests.replace("stable behavior", "changed behavior"),
        _ => tests,
    };
    fs::write(work.join("app.test.cjs"), tests).unwrap();
}

pub fn read_json(file: &Path) -> Value {
    serde_json::from_slice(&fs::read(file).unwrap()).unwrap()
}

pub fn git(directory: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(directory)
        .output()
        .unwrap();
    assert_success(&output);
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

pub fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
