use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

pub struct RuntimeProject {
    pub directory: tempfile::TempDir,
    pub repo: PathBuf,
    pub tools: PathBuf,
    pub version: String,
    pub rung: String,
}

impl RuntimeProject {
    pub fn new(version: &str) -> Self {
        let directory = tempfile::tempdir_in(std::env::temp_dir().canonicalize().unwrap()).unwrap();
        let repo = directory.path().join("runtime project");
        let tools = directory.path().join("tools");
        fs::create_dir_all(&repo).unwrap();
        fs::create_dir_all(&tools).unwrap();
        for tool in ["git", "sh", "python3"] {
            symlink(executable(tool).unwrap(), tools.join(tool)).unwrap();
        }
        let project = Self {
            directory,
            repo,
            tools,
            version: version.to_owned(),
            rung: format!("python@{}", version.rsplit_once('.').unwrap().0),
        };
        project.write_project();
        project.plan_and_freeze();
        project
    }

    fn write_project(&self) {
        fs::write(
            self.repo.join("pyproject.toml"),
            "[project]\nrequires-python = '>=3.8' # preserve this comment\n",
        )
        .unwrap();
        fs::write(
            self.repo.join("test_runtime.py"),
            "import pathlib\nimport sys\nimport unittest\n\nclass RuntimeTests(unittest.TestCase):\n    def test_interpreter(self):\n        print('runtime=' + '.'.join(map(str, sys.version_info[:3])))\n        self.assertGreaterEqual(sys.version_info[:2], (3, 8))\n        self.assertEqual(pathlib.Path(sys.prefix), pathlib.Path.cwd() / '.venv')\n",
        )
        .unwrap();
        fs::write(
            self.repo.join(".gitignore"),
            ".upgrade/\n.venv/\n__pycache__/\n",
        )
        .unwrap();
        let environment = Command::new("python3")
            .args(["-m", "venv", "--without-pip"])
            .arg(self.repo.join(".venv"))
            .output()
            .unwrap();
        assert_success(&environment);
        self.git(&["init", "-q"]);
        self.git(&["config", "user.name", "Fixture"]);
        self.git(&["config", "user.email", "fixture@example.org"]);
        self.git(&["add", "-A"]);
        self.git(&["commit", "-qm", "baseline"]);
    }

    fn plan_and_freeze(&self) {
        let cache = self.repo.join(".upgrade/cache/python/runtime");
        fs::create_dir_all(&cache).unwrap();
        fs::write(
            cache.join("python.json"),
            json!({
                "schema":"upgrade-anything/versions@1",
                "query":{"ecosystem":"python", "kind":"runtime", "name":"python"},
                "versions":["3.8.0", self.version], "dependencies":[],
                "release_notes_url":null, "lts_majors":[]
            })
            .to_string(),
        )
        .unwrap();
        assert_success(&self.run(&[
            "plan",
            "--offline",
            "--json",
            "--to",
            &format!("python@{}", self.version),
        ]));
        let output = self
            .command(&["freeze", "--test-cmd", "python3 -m unittest discover"])
            .env(
                "PATH",
                std::env::join_paths([self.repo.join(".venv/bin"), self.tools.clone()]).unwrap(),
            )
            .output()
            .unwrap();
        assert_success(&output);
        let baseline = self.json(".upgrade/baseline/baseline.json");
        assert_eq!(baseline["test"]["exit_code"], 0);
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_upgrade-anything"));
        command
            .args(args)
            .arg("--repo")
            .arg(&self.repo)
            .env("PATH", &self.tools)
            .env("UV_OFFLINE", "1")
            .env("PIP_NO_INDEX", "1")
            .env("GIT_AUTHOR_NAME", "Upgrade Test")
            .env("GIT_AUTHOR_EMAIL", "upgrade-test@example.org")
            .env("GIT_COMMITTER_NAME", "Upgrade Test")
            .env("GIT_COMMITTER_EMAIL", "upgrade-test@example.org");
        command
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    pub fn worktree(&self) -> PathBuf {
        self.repo.join(".upgrade/worktrees").join(&self.rung)
    }

    pub fn json(&self, relative: &str) -> Value {
        serde_json::from_slice(&fs::read(self.repo.join(relative)).unwrap()).unwrap()
    }

    pub fn gate(&self) -> (Output, Value) {
        let output = self.run(&[
            "gate",
            "--worktree",
            self.worktree().to_str().unwrap(),
            "--json",
        ]);
        let report = serde_json::from_slice(&output.stdout).unwrap();
        (output, report)
    }

    pub fn git(&self, args: &[&str]) -> String {
        git(&self.repo, args)
    }

    pub fn fake_uv(&self, fail_install: bool) {
        let script = format!(
            "#!{}\n{}\n{}",
            executable("python3").unwrap().display(),
            "import json, pathlib, shutil, subprocess, sys",
            FAKE_UV.replace("FAIL_INSTALL", if fail_install { "True" } else { "False" })
        );
        let path = self.tools.join("uv");
        fs::write(&path, script).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

const FAKE_UV: &str = r#"
args = sys.argv[1:]
pathlib.Path('.upgrade').mkdir(exist_ok=True)
with pathlib.Path('.upgrade/uv-calls').open('a') as log:
    log.write(json.dumps(args) + '\n')
if args[:2] == ['python', 'install']:
    assert '--no-bin' in args and '--no-registry' in args
    if FAIL_INSTALL:
        print('fixture runtime download unavailable offline', file=sys.stderr)
        sys.exit(1)
elif args[0] == 'venv':
    assert '--managed-python' in args and '--no-python-downloads' in args
    if '--clear' in args and pathlib.Path('.venv').exists():
        shutil.rmtree('.venv')
    sys.exit(subprocess.call([sys.executable, '-m', 'venv', '--without-pip', '.venv']))
else:
    sys.exit(91)
"#;

pub fn executable(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|path| path.join(name))
        .find(|path| path.is_file())
}

pub fn python_version() -> String {
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import sys; print('.'.join(map(str, sys.version_info[:3])))",
        ])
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

pub fn git(repo: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .unwrap();
    assert_success(&output);
    String::from_utf8(output.stdout).unwrap()
}
