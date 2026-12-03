use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

use serde_json::{Value, json};

pub struct NodeFixture {
    _directory: tempfile::TempDir,
    pub repo: PathBuf,
    tools: PathBuf,
}

impl NodeFixture {
    pub fn new() -> Self {
        let directory = tempfile::tempdir_in(std::env::temp_dir().canonicalize().unwrap()).unwrap();
        let repo = directory.path().join("node project");
        fs::create_dir_all(&repo).unwrap();
        copy_project(&repo);
        let tools = prepare_npm(&repo);
        let fixture = Self {
            _directory: directory,
            repo,
            tools,
        };
        fixture.pack_versions();
        assert_success(&fixture.command("npm", &["install"], &fixture.repo));
        fixture.initialize_git();
        fixture.plan_and_freeze();
        fixture
    }

    pub fn worktree(&self) -> PathBuf {
        self.repo.join(".upgrade/worktrees/fake-node-upgrade@2")
    }

    pub fn run(&self, arguments: &[&str]) -> Output {
        self.command(
            env!("CARGO_BIN_EXE_upgrade-anything"),
            arguments,
            &self.repo,
        )
    }

    pub fn run_without_agents(&self, arguments: &[&str]) -> Output {
        let path = self.path_without_agents();
        let mut command = self.build_command(
            env!("CARGO_BIN_EXE_upgrade-anything"),
            arguments,
            &self.repo,
        );
        command.env("PATH", path);
        command.output().unwrap()
    }

    pub fn fixture_path(&self) -> std::ffi::OsString {
        let mut paths = vec![self.tools.clone()];
        paths.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        std::env::join_paths(paths).unwrap()
    }

    pub fn spawn(&self, arguments: &[&str]) -> Child {
        self.build_command(
            env!("CARGO_BIN_EXE_upgrade-anything"),
            arguments,
            &self.repo,
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
    }

    pub fn go(&self, agent: Option<&str>) -> Output {
        let mut arguments = vec!["go", "--next", "--rounds", "1"];
        if let Some(agent) = agent {
            arguments.extend(["--agent", agent]);
        }
        self.run(&arguments)
    }

    pub fn git(&self, directory: &Path, arguments: &[&str]) -> String {
        let output = self.command("git", arguments, directory);
        assert_success(&output);
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    pub fn installs(&self) -> Vec<Value> {
        fs::read_to_string(self.tools.join("installs.jsonl"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    fn command(&self, program: &str, arguments: &[&str], directory: &Path) -> Output {
        self.build_command(program, arguments, directory)
            .output()
            .unwrap()
    }

    fn build_command(&self, program: &str, arguments: &[&str], directory: &Path) -> Command {
        let mut paths = vec![self.tools.clone()];
        paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
        let mut command = Command::new(program);
        command
            .args(arguments)
            .current_dir(directory)
            .env("PATH", std::env::join_paths(paths).unwrap())
            .env("GIT_AUTHOR_NAME", "Upgrade Test")
            .env("GIT_AUTHOR_EMAIL", "upgrade-test@example.org")
            .env("GIT_COMMITTER_NAME", "Upgrade Test")
            .env("GIT_COMMITTER_EMAIL", "upgrade-test@example.org");
        command
    }

    fn path_without_agents(&self) -> std::ffi::OsString {
        let directory = self.repo.join(".upgrade/no-agent-tools");
        fs::create_dir_all(&directory).unwrap();
        for name in ["git", "sh", "node"] {
            let executable = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                .map(|path| path.join(name))
                .find(|path| path.is_file())
                .unwrap();
            symlink(executable, directory.join(name)).unwrap();
        }
        std::env::join_paths([&self.tools, &directory]).unwrap()
    }

    fn pack_versions(&self) {
        fs::create_dir_all(self.repo.join("packages")).unwrap();
        for version in ["v1", "v2", "v3"] {
            let source = fixture_path().join("packages").join(version);
            let output = self.command(
                "npm",
                &[
                    "pack",
                    source.to_str().unwrap(),
                    "--offline",
                    "--ignore-scripts",
                    "--pack-destination",
                    "packages",
                ],
                &self.repo,
            );
            assert_success(&output);
        }
    }

    fn initialize_git(&self) {
        for arguments in [
            vec!["init", "-q"],
            vec!["config", "user.name", "Fixture"],
            vec!["config", "user.email", "fixture@example.org"],
            vec!["add", "-A"],
            vec!["commit", "-qm", "fixture"],
        ] {
            self.git(&self.repo, &arguments);
        }
    }

    fn plan_and_freeze(&self) {
        let cache = self.repo.join(".upgrade/cache/node/package");
        fs::create_dir_all(&cache).unwrap();
        let catalog = json!({
            "schema": "upgrade-anything/versions@1",
            "query": {"ecosystem": "node", "kind": "package", "name": "fake-node-upgrade"},
            "versions": ["1.0.0", "2.0.0"], "dependencies": [], "lts_majors": [],
            "release_notes_url": null
        });
        fs::write(cache.join("fake-node-upgrade.json"), catalog.to_string()).unwrap();
        assert_success(&self.run(&["plan", "--offline", "--json"]));
        assert_success(&self.run(&["freeze"]));
        let baseline = read_json(&self.repo.join(".upgrade/baseline/baseline.json"));
        assert_eq!(baseline["test"]["command"], "npm test");
        assert_eq!(baseline["test"]["exit_code"], 0);
        assert_eq!(
            baseline["test_inventory"]["files"][0]["path"],
            "app.test.js"
        );
        assert_eq!(baseline["test_inventory"]["files"][0]["test_functions"], 1);
        assert_eq!(baseline["test_inventory"]["files"][0]["assertions"], 1);
    }
}

fn fixture_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/node-upgrade")
}

fn copy_project(repo: &Path) {
    fs::create_dir_all(repo.join("agents")).unwrap();
    for file in [
        "package.json",
        "app.js",
        "app.test.js",
        ".gitignore",
        ".npmrc",
        "agents/fix.cjs",
        "agents/skip.cjs",
    ] {
        fs::copy(fixture_path().join(file), repo.join(file)).unwrap();
    }
}

fn prepare_npm(repo: &Path) -> PathBuf {
    let output = Command::new("sh")
        .args(["-c", "command -v npm"])
        .output()
        .unwrap();
    assert_success(&output);
    let npm = String::from_utf8(output.stdout).unwrap().trim().to_owned();
    assert!(Path::new(&npm).is_absolute());
    let tools = repo.join(".upgrade/npm-tools");
    fs::create_dir_all(&tools).unwrap();
    let executable = tools.join("npm");
    fs::copy(fixture_path().join("npm.cjs"), &executable).unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    let config = json!({"schema": "upgrade-anything/npm-fixture-tools@1", "executable": npm});
    fs::write(tools.join("npm.json"), config.to_string()).unwrap();
    tools
}

pub fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

pub fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
