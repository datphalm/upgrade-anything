//! Child processes: every command the tool runs goes through here for output capture,
//! timeouts, Ctrl+C cancellation, process-group cleanup and the project-local PATH.

use std::io;
use std::process::{Command, Output, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use command_group::{CommandGroup, GroupChild};

mod pipes;
use pipes::Pipes;

pub(crate) const PROCESS_TIMEOUT: Duration = Duration::from_secs(30 * 60);
pub(crate) const PROCESS_TIMEOUT_SECS: u64 = 30 * 60;

pub(crate) fn project_path(target: &std::path::Path) -> Result<std::ffi::OsString> {
    let mut paths = vec![
        crate::python_runtime::bin_directory(target),
        target.join("node_modules/.bin"),
    ];
    paths.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    std::env::join_paths(paths).context("building project executable PATH")
}

#[derive(Clone, Default)]
pub(crate) struct Cancellation(Arc<AtomicBool>);

impl Cancellation {
    pub(crate) fn install_ctrlc_handler() -> Result<Self> {
        let cancellation = Self::default();
        let flag = Arc::clone(&cancellation.0);
        ctrlc::set_handler(move || flag.store(true, Ordering::SeqCst))
            .context("installing Ctrl+C cleanup handler")?;
        Ok(cancellation)
    }

    pub(crate) fn requested(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// The program to launch for a tool name. Node package managers are `.cmd` shims on
/// Windows, which `Command` does not find by their bare name.
pub(crate) fn program(name: &str) -> String {
    if cfg!(windows) && matches!(name, "npm" | "npx" | "pnpm" | "yarn" | "corepack") {
        format!("{name}.cmd")
    } else {
        name.to_owned()
    }
}

/// The POSIX shell that runs test, agent and CLI commands. On Windows, PowerShell users often
/// have no `sh` on PATH, so fall back to the one Git for Windows ships next to `git.exe`.
pub(crate) fn shell() -> std::ffi::OsString {
    static SHELL: std::sync::OnceLock<std::ffi::OsString> = std::sync::OnceLock::new();
    SHELL
        .get_or_init(|| {
            if cfg!(windows) && on_path("sh").is_none() {
                git_for_windows_shell()
                    .map_or_else(|| "sh".into(), std::path::PathBuf::into_os_string)
            } else {
                "sh".into()
            }
        })
        .clone()
}

/// Whether `program` (or `program.exe` on Windows) is a file in one of the PATH directories.
pub(crate) fn executable_on_path(program: &str) -> bool {
    on_path(program).is_some()
}

/// Quotes one word for a POSIX shell: `it's` becomes `'it'\''s'`.
pub(crate) fn shell_quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', "'\\''"))
}

fn on_path(program: &str) -> Option<std::path::PathBuf> {
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths).find_map(|directory| {
        [
            program.to_owned(),
            format!("{program}{}", std::env::consts::EXE_SUFFIX),
        ]
        .into_iter()
        .map(|name| directory.join(name))
        .find(|candidate| candidate.is_file())
    })
}

/// `git.exe` lives in `cmd`, `bin` or `mingw64/bin` of a Git for Windows install, whose root
/// holds `bin/sh.exe` (a wrapper that puts the MSYS tools on PATH) and `usr/bin/sh.exe`.
fn git_for_windows_shell() -> Option<std::path::PathBuf> {
    shell_beside_git(&on_path("git")?)
}

fn shell_beside_git(git: &std::path::Path) -> Option<std::path::PathBuf> {
    git.ancestors().skip(1).take(3).find_map(|root| {
        ["bin/sh.exe", "usr/bin/sh.exe"]
            .into_iter()
            .map(|relative| root.join(relative))
            .find(|candidate| candidate.is_file())
    })
}

pub(crate) fn output(command: &mut Command, stage: &str) -> Result<Output> {
    execute(command, None, None, stage, PROCESS_TIMEOUT)
}

pub(crate) fn output_cancellable(
    command: &mut Command,
    input: Option<&[u8]>,
    stage: &str,
    cancellation: &Cancellation,
) -> Result<Output> {
    execute(command, input, Some(cancellation), stage, PROCESS_TIMEOUT)
}

/// Runs a command whose deadline is an expected outcome rather than an error, such as an
/// agent round. Returns the output and whether the deadline stopped the command.
pub(crate) fn output_with_deadline(
    command: &mut Command,
    stage: &str,
    cancellation: &Cancellation,
    timeout: Duration,
) -> Result<(Output, bool)> {
    run(command, None, Some(cancellation), stage, timeout)
}

fn execute(
    command: &mut Command,
    input: Option<&[u8]>,
    cancellation: Option<&Cancellation>,
    stage: &str,
    timeout: Duration,
) -> Result<Output> {
    let program = command.get_program().to_string_lossy().into_owned();
    let (output, timed_out) = run(command, input, cancellation, stage, timeout)?;
    if timed_out {
        bail!(
            "{stage} with {program} timed out after {} seconds",
            timeout.as_secs()
        );
    }
    Ok(output)
}

fn run(
    command: &mut Command,
    input: Option<&[u8]>,
    cancellation: Option<&Cancellation>,
    stage: &str,
    timeout: Duration,
) -> Result<(Output, bool)> {
    if cancellation.is_some_and(Cancellation::requested) {
        bail!("{stage} interrupted by Ctrl+C");
    }
    let program = command.get_program().to_string_lossy().into_owned();
    configure(command, input.is_some());
    let mut child = spawn(command, &program, stage)?;
    let pipes = Pipes::start(child.inner(), input)?;
    let (status, timed_out, interrupted) = wait(&mut child, &pipes, cancellation, timeout)?;
    let output = pipes.finish(status);
    if interrupted {
        bail!("{stage} with {program} interrupted by Ctrl+C");
    }
    Ok((output?, timed_out))
}

fn configure(command: &mut Command, has_input: bool) {
    command
        .stdin(if has_input {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
}

fn spawn(command: &mut Command, program: &str, stage: &str) -> Result<GroupChild> {
    command.group_spawn().map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            anyhow::anyhow!("{stage}: required tool `{program}` was not found")
        } else {
            anyhow::Error::new(error).context(format!("starting {program} for {stage}"))
        }
    })
}

fn wait(
    child: &mut GroupChild,
    pipes: &Pipes,
    cancellation: Option<&Cancellation>,
    timeout: Duration,
) -> Result<(std::process::ExitStatus, bool, bool)> {
    let started = Instant::now();
    loop {
        let interrupted = cancellation.is_some_and(Cancellation::requested);
        let timed_out = started.elapsed() >= timeout;
        if interrupted || timed_out || pipes.exceeded() {
            terminate(child)?;
            let status = child.wait().context("waiting for stopped process")?;
            return Ok((status, timed_out, interrupted));
        }
        if let Some(status) = child.try_wait().context("checking process status")?
            && pipes.finished()
        {
            return Ok((status, false, false));
        }
        thread::sleep(Duration::from_millis(20));
    }
}

fn terminate(child: &mut GroupChild) -> Result<()> {
    match child.kill() {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::InvalidInput => Ok(()),
        Err(error) => {
            // A process can exit after its output exceeds the limit but before this kill.
            if child
                .try_wait()
                .context("checking stopped process status")?
                .is_some()
            {
                Ok(())
            } else {
                Err(error).context("stopping process group")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;
    use std::time::Duration;

    #[cfg(unix)]
    use super::Cancellation;
    use super::execute;

    #[test]
    fn missing_tools_have_a_clear_error() {
        let mut command = Command::new("upgrade-anything-missing-test-tool");
        let error = execute(
            &mut command,
            None,
            None,
            "running fixture",
            Duration::from_secs(1),
        )
        .unwrap_err();
        assert!(error.to_string().contains("required tool"));
        assert!(
            error
                .to_string()
                .contains("upgrade-anything-missing-test-tool")
        );
    }

    #[test]
    fn shell_quote_survives_single_quotes_and_spaces() {
        assert_eq!(super::shell_quote("plain"), "'plain'");
        assert_eq!(super::shell_quote("it's a dir"), r"'it'\''s a dir'");
    }

    #[test]
    fn git_for_windows_shell_is_found_from_each_git_location() {
        let root = tempfile::tempdir().unwrap();
        let shell = root.path().join("bin/sh.exe");
        std::fs::create_dir_all(shell.parent().unwrap()).unwrap();
        std::fs::write(&shell, "").unwrap();
        for git in ["cmd/git.exe", "bin/git.exe", "mingw64/bin/git.exe"] {
            assert_eq!(
                super::shell_beside_git(&root.path().join(git)),
                Some(shell.clone())
            );
        }
        assert_eq!(
            super::shell_beside_git(&root.path().join("a/b/c/git.exe")),
            None
        );
    }

    #[cfg(unix)]
    #[test]
    fn timed_out_process_groups_are_terminated() {
        let mut command = Command::new("sh");
        command.args(["-c", "sleep 10"]);
        let cancellation = Cancellation::default();
        let result = execute(
            &mut command,
            None,
            Some(&cancellation),
            "running timed fixture",
            Duration::from_millis(40),
        );
        assert!(result.unwrap_err().to_string().contains("timed out"));
    }

    #[cfg(unix)]
    #[test]
    fn stopping_an_already_reaped_process_group_is_harmless() {
        use command_group::CommandGroup;

        let mut child = Command::new("sh")
            .args(["-c", "exit 0"])
            .group_spawn()
            .unwrap();
        assert!(child.wait().unwrap().success());
        super::terminate(&mut child).unwrap();
        assert!(child.wait().unwrap().success());
    }

    #[test]
    fn excessive_process_output_is_an_error_instead_of_silent_truncation() {
        for stream in ["stdout", "stderr"] {
            let mut command = Command::new(crate::python_runtime::SYSTEM_PYTHON);
            command.args([
                "-c",
                &format!("import sys; sys.{stream}.buffer.write(b'x' * (16 * 1024 * 1024 + 1))"),
            ]);
            let error = execute(
                &mut command,
                None,
                None,
                "running verbose fixture",
                Duration::from_secs(10),
            )
            .unwrap_err();
            assert!(
                format!("{error:#}").contains("16 MiB capture limit"),
                "{error:#}"
            );
        }
    }
}
