//! `upgrade-anything demo`: an offline, thirty-second run of the README example. A tiny blog
//! project upgrades a slug library from 1.0 to 2.0; all of its tests still pass, and the gate
//! reports the recorded calls whose results changed.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Output};

use anyhow::{Context, Result, bail, ensure};

use crate::python_runtime::{self, SYSTEM_PYTHON};
use crate::style;

const MAKE_WHEELS: &str = r#"import pathlib, sys, zipfile

V1 = '''import re
import unicodedata


def slugify(text):
    text = unicodedata.normalize("NFKD", text).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")
'''
V2 = '''import re


def slugify(text):
    """2.0: three times faster, no unicodedata."""
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")
'''
for version, source in (("1.0.0", V1), ("2.0.0", V2)):
    info = f"tinyslug-{version}.dist-info"
    files = {
        "tinyslug/__init__.py": source,
        f"{info}/METADATA": f"Metadata-Version: 2.1\nName: tinyslug\nVersion: {version}\n",
        f"{info}/WHEEL": "Wheel-Version: 1.0\nGenerator: demo\nRoot-Is-Purelib: true\nTag: py3-none-any\n",
    }
    files[f"{info}/RECORD"] = "".join(f"{name},,\n" for name in [*files, f"{info}/RECORD"])
    target = pathlib.Path(sys.argv[1]) / f"tinyslug-{version}-py3-none-any.whl"
    with zipfile.ZipFile(target, "w") as wheel:
        for name, content in files.items():
            wheel.writestr(name, content)
"#;

const BLOG: &str = r#"from tinyslug import slugify


def post_url(title, year):
    return f"/{year}/{slugify(title)}/"


def tag_url(tag):
    return f"/tags/{slugify(tag)}/"
"#;

const TESTS: &str = r#"import unittest

from blog import post_url, tag_url


class UrlTests(unittest.TestCase):
    def test_post_url(self):
        self.assertEqual(post_url("Hello World", 2026), "/2026/hello-world/")

    def test_urls_are_lowercase_and_safe(self):
        for title in ["Café Crème Brûlée", "Zürich in winter"]:
            url = post_url(title, 2026)
            self.assertEqual(url, url.lower())
            self.assertNotIn(" ", url)

    def test_tag_url(self):
        self.assertTrue(tag_url("Résumé tips").startswith("/tags/"))


if __name__ == "__main__":
    unittest.main()
"#;

const VERSIONS: &str = r#"{
  "schema": "upgrade-anything/versions@1",
  "query": {"ecosystem": "python", "kind": "package", "name": "tinyslug"},
  "versions": ["1.0.0", "2.0.0"],
  "dependencies": [],
  "lts_majors": [],
  "release_notes_url": null
}
"#;

/// The venv interpreter as the test command names it, relative to the project.
const TEST_PYTHON: &str = if cfg!(windows) {
    ".venv/Scripts/python.exe"
} else {
    ".venv/bin/python"
};

pub fn run(keep: bool) -> Result<ExitCode> {
    let root = std::env::temp_dir().join(format!(
        "upgrade-anything-demo-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis())
    ));
    fs::create_dir_all(&root).with_context(|| format!("creating {}", root.display()))?;
    let result = demonstrate(&root);
    if keep {
        println!(
            "\nThe demo project is kept at {}",
            root.join("blog").display()
        );
    } else {
        let _ = fs::remove_dir_all(&root);
    }
    result
}

fn demonstrate(root: &Path) -> Result<ExitCode> {
    let wheels = root.join("wheels");
    let repo = root.join("blog");
    fs::create_dir_all(&wheels)?;
    fs::create_dir_all(&repo)?;
    println!("Setting up a small blog project that depends on tinyslug 1.0.0 (offline)...");
    build_wheels(root, &wheels)?;
    write_project(&repo)?;
    install(&repo, &wheels)?;
    run_tests(&repo)?;

    let test_command = format!("{TEST_PYTHON} -m unittest");
    show(&format!(
        "upgrade-anything freeze --calls --test-cmd \"{test_command}\""
    ));
    let freeze = itself(&repo, &wheels)?
        .args(["freeze", "--calls", "--test-cmd", &test_command])
        .output()
        .context("running freeze")?;
    relay(&freeze);
    ensure!(freeze.status.success(), "the demo freeze failed");

    show("upgrade-anything up tinyslug@2 --offline --rounds 0");
    let upgrade = itself(&repo, &wheels)?
        .args(["up", "tinyslug@2", "--offline", "--rounds", "0"])
        .output()
        .context("running up")?;
    relay(&upgrade);
    let stdout = style::plain(&String::from_utf8_lossy(&upgrade.stdout));
    if upgrade.status.success() || !stdout.contains("call drift: blog:post_url") {
        bail!("the demo did not report the expected call drift");
    }
    println!(
        "\nAll 3 tests passed on tinyslug 2.0.0, so CI would be green. The calls recorded during\n\
         the tests show that every URL with an accented title changed: existing links would break.\n\
         Try it on your project: upgrade-anything freeze --calls, then upgrade-anything up <package>@<version>."
    );
    Ok(ExitCode::SUCCESS)
}

/// Two releases of a tiny slug library; 2.0 drops the Unicode transliteration step.
fn build_wheels(root: &Path, wheels: &Path) -> Result<()> {
    let script = root.join("make_wheels.py");
    fs::write(&script, MAKE_WHEELS)?;
    quiet(
        Command::new(SYSTEM_PYTHON).arg(&script).arg(wheels),
        "building the demo wheels (the demo needs Python 3.9+ with venv on PATH)",
    )?;
    Ok(())
}

fn write_project(repo: &Path) -> Result<()> {
    fs::write(repo.join("requirements.txt"), "tinyslug==1.0.0\n")?;
    fs::write(repo.join("blog.py"), BLOG)?;
    fs::write(repo.join("test_blog.py"), TESTS)?;
    fs::write(repo.join(".gitignore"), ".upgrade/\n.venv/\n__pycache__/\n")?;
    for arguments in [
        &["init", "-q"][..],
        &["config", "user.name", "upgrade-anything demo"],
        &["config", "user.email", "upgrade-anything-demo@example.org"],
        &["config", "commit.gpgsign", "false"],
        &["add", "-A"],
        &["commit", "-qm", "blog"],
    ] {
        quiet(
            Command::new("git").args(arguments).current_dir(repo),
            "creating the demo Git repository",
        )?;
    }
    let cache = repo.join(".upgrade/cache/python/package");
    fs::create_dir_all(&cache)?;
    fs::write(cache.join("tinyslug.json"), VERSIONS)?;
    Ok(())
}

fn install(repo: &Path, wheels: &Path) -> Result<()> {
    quiet(
        Command::new(SYSTEM_PYTHON)
            .args(["-m", "venv", ".venv"])
            .current_dir(repo),
        "creating the demo virtual environment",
    )?;
    let mut pip = Command::new(python_runtime::interpreter(repo));
    pip.args(["-m", "pip", "install", "-q", "-r", "requirements.txt"])
        .current_dir(repo);
    quiet(offline_pip(&mut pip, wheels), "installing tinyslug 1.0.0")?;
    Ok(())
}

fn run_tests(repo: &Path) -> Result<()> {
    show(&format!("{TEST_PYTHON} -m unittest"));
    let tests = quiet(
        Command::new(python_runtime::interpreter(repo))
            .args(["-m", "unittest"])
            .current_dir(repo),
        "running the demo tests",
    )?;
    let summary = String::from_utf8_lossy(&tests.stderr);
    let lines = summary.lines().collect::<Vec<_>>();
    for line in &lines[lines.len().saturating_sub(3)..] {
        println!("{line}");
    }
    Ok(())
}

/// pip resolves tinyslug from the demo's wheels only.
fn offline_pip<'a>(command: &'a mut Command, wheels: &Path) -> &'a mut Command {
    command
        .env("PIP_NO_INDEX", "1")
        .env("PIP_FIND_LINKS", wheels)
        .env("PIP_DISABLE_PIP_VERSION_CHECK", "1")
}

fn itself(repo: &Path, wheels: &Path) -> Result<Command> {
    let executable: PathBuf = std::env::current_exe().context("locating upgrade-anything")?;
    let mut command = Command::new(executable);
    offline_pip(&mut command, wheels).current_dir(repo);
    // Its output is captured and relayed, so it would otherwise see a pipe and drop its styles.
    if style::stdout_is_styled() {
        command.env("CLICOLOR_FORCE", "1");
    }
    Ok(command)
}

fn quiet(command: &mut Command, stage: &str) -> Result<Output> {
    let output = command.output().with_context(|| stage.to_owned())?;
    if !output.status.success() {
        bail!(
            "{stage} failed ({}):\n{}{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(output)
}

fn relay(output: &Output) {
    anstream::print!("{}", String::from_utf8_lossy(&output.stdout));
    anstream::eprint!("{}", String::from_utf8_lossy(&output.stderr));
}

fn show(command: &str) {
    anstream::println!(
        "\n{} {}",
        style::paint(style::GOOD.bold(), "$"),
        style::paint(style::BOLD, command)
    );
}
