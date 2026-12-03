//! upgrade-anything: upgrade a dependency one version rung at a time, let a coding agent
//! repair each rung, and prove the result keeps behavior (see docs/architecture.md).
//!
//! This file defines the command line and maps each command to its module; it holds no
//! other logic.

#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::too_many_lines
    )
)]

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use rust_anything as _;

pub mod clean;
mod demo;
pub mod ecosystem;
pub mod freeze;
pub mod gate;
pub mod go;
mod mcp;
mod node_runtime;
pub mod oracle;
pub mod plan;
pub(crate) mod process;
mod python_runtime;
pub mod report;
pub mod scan;
pub mod setup;
pub mod state;
pub mod status;
mod style;
pub mod up;
pub mod version;
mod worktree;

#[derive(Debug, Parser)]
#[command(
    name = "upgrade-anything",
    bin_name = "upgrade-anything",
    version,
    about
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Upgrade a package or runtime through planning, baseline recording, and verified rungs.
    Up(UpArgs),
    /// Run an offline demo (under 20 seconds): an upgrade whose tests all pass while recorded calls change.
    Demo(DemoArgs),
    /// Detect dependencies and write the version ladder to .upgrade/plan.json.
    Plan(PlanArgs),
    /// Record the baseline: test outcomes and, optionally, Python calls and CLI/HTTP output.
    Freeze(FreezeArgs),
    /// Upgrade one planned rung in its own Git worktree, let the agent repair it, then gate it.
    Go(GoArgs),
    /// Compare an upgraded checkout against the baseline and print the verdict.
    Gate(GateArgs),
    /// Show the plan, the baseline and the state of every rung.
    Status(StatusArgs),
    /// Write a Markdown or HTML report for one rung or all rungs.
    Report(ReportArgs),
    /// Remove the worktrees of one rung or all rungs; branches and saved progress stay.
    Clean(CleanArgs),
    /// Install the upgrade-anything skill for Claude Code, Codex and OpenCode.
    Setup(SetupArgs),
    /// Serve plan, freeze, gate, and status as MCP tools over stdio; never launch an agent.
    Mcp(McpArgs),
}

#[derive(Debug, Args)]
struct DemoArgs {
    /// Keep the demo project (with its baseline, worktree and report) instead of deleting it.
    #[arg(long)]
    keep: bool,
}

#[derive(Debug, Args)]
struct PlanArgs {
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    #[arg(long)]
    only: Option<String>,
    #[arg(long)]
    to: Option<String>,
    #[arg(long)]
    offline: bool,
    #[arg(long)]
    json: bool,
    #[arg(long, requires = "scan")]
    rung: Option<String>,
    #[arg(long, requires = "rung")]
    scan: bool,
}

#[derive(Debug, Args)]
struct FreezeArgs {
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    #[arg(long)]
    test_cmd: Option<String>,
    #[arg(long = "cli")]
    cli_commands: Vec<String>,
    #[arg(long)]
    http: Option<String>,
    #[arg(long)]
    force: bool,
    #[arg(long)]
    calls: bool,
}

#[derive(Debug, Args)]
struct GoArgs {
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    #[arg(long, group = "rung_selection")]
    rung: Option<String>,
    #[arg(long, group = "rung_selection")]
    next: bool,
    #[arg(long)]
    agent: Option<String>,
    #[arg(long, default_value_t = 3)]
    rounds: u32,
    /// Minutes before an agent round is stopped; its changes are still gated.
    #[arg(long, default_value_t = 30)]
    agent_timeout: u64,
    #[arg(long, conflicts_with = "next")]
    resume: bool,
}

impl GoArgs {
    fn agent(&self) -> Option<go::Agent<'_>> {
        self.agent.as_deref().map(|command| go::Agent {
            command,
            rounds: self.rounds,
            timeout: std::time::Duration::from_secs(self.agent_timeout * 60),
        })
    }
}

#[derive(Debug, Args)]
struct CleanArgs {
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    #[arg(long, group = "clean_target")]
    rung: Option<String>,
    #[arg(long, group = "clean_target")]
    all: bool,
}

#[derive(Debug, Args)]
struct GateArgs {
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    #[arg(long)]
    worktree: Option<PathBuf>,
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Args)]
struct StatusArgs {
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Args)]
struct McpArgs {
    /// Original repository used by every tool in this server session.
    #[arg(long, default_value = ".")]
    repo: PathBuf,
}

#[derive(Debug, Args)]
struct ReportArgs {
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    #[arg(long)]
    rung: Option<String>,
    #[arg(long, value_parser = ["md", "html"], default_value = "md")]
    format: String,
    #[arg(long)]
    pr_body: bool,
}

#[derive(Debug, Args)]
struct SetupArgs {
    #[arg(long, value_delimiter = ',', default_value = "claude,codex,opencode")]
    agents: Vec<setup::Agent>,
    #[arg(long)]
    home: Option<PathBuf>,
    #[arg(long)]
    dry_run: bool,
}

#[derive(Debug, Args)]
struct UpArgs {
    /// Package or runtime target, such as django@5, express@5, or node@22.
    target: String,
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    /// Use cached version catalogs without registry requests.
    #[arg(long)]
    offline: bool,
    /// Repair command containing {task}; otherwise detect claude, codex, then opencode.
    #[arg(long)]
    agent: Option<String>,
    #[arg(long, default_value_t = 3)]
    rounds: u32,
    /// Minutes before an agent round is stopped; its changes are still gated.
    #[arg(long, default_value_t = 30)]
    agent_timeout: u64,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli.command) {
        Ok(code) => code,
        Err(error) => {
            anstream::eprintln!("{} {error:#}", style::paint(style::BAD.bold(), "error:"));
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<ExitCode> {
    match command {
        Command::Plan(args) => run_plan(args),
        Command::Freeze(args) => run_locked(&args.repo, || {
            freeze::run(
                &args.repo,
                args.test_cmd.as_deref(),
                args.cli_commands.as_slice(),
                args.http.as_deref(),
                args.force,
                args.calls,
            )?;
            Ok(ExitCode::SUCCESS)
        }),
        Command::Gate(args) => run_locked(&args.repo, || {
            gate::run(&args.repo, args.worktree.as_deref(), args.json)
        }),
        Command::Go(args) => run_locked(&args.repo, || {
            let agent = args.agent();
            go::run(
                &args.repo,
                args.rung.as_deref(),
                args.next,
                agent.as_ref(),
                args.resume,
            )
        }),
        Command::Clean(args) => run_locked(&args.repo, || {
            clean::run(&args.repo, args.rung.as_deref(), args.all)?;
            Ok(ExitCode::SUCCESS)
        }),
        Command::Status(args) => {
            status::run(&args.repo, args.json)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Report(args) => run_report(args),
        Command::Setup(args) => run_setup(args),
        Command::Up(args) => run_up(args),
        Command::Mcp(args) => run_mcp(args),
        Command::Demo(args) => demo::run(args.keep),
    }
}

fn run_mcp(args: McpArgs) -> Result<ExitCode> {
    mcp::run(&args.repo)?;
    Ok(ExitCode::SUCCESS)
}

fn run_setup(args: SetupArgs) -> Result<ExitCode> {
    setup::run(&args.agents, args.home.as_deref(), args.dry_run)?;
    Ok(ExitCode::SUCCESS)
}

fn run_up(args: UpArgs) -> Result<ExitCode> {
    let seconds = args
        .agent_timeout
        .checked_mul(60)
        .context("agent timeout is too large; pass a smaller number of minutes")?;
    run_locked(&args.repo, || {
        up::run(
            &args.repo,
            &args.target,
            args.offline,
            args.agent.as_deref(),
            args.rounds,
            std::time::Duration::from_secs(seconds),
        )
    })
}

fn run_report(args: ReportArgs) -> Result<ExitCode> {
    report::run(&args.repo, args.rung.as_deref(), &args.format, args.pr_body)?;
    Ok(ExitCode::SUCCESS)
}

fn run_plan(args: PlanArgs) -> Result<ExitCode> {
    run_locked(&args.repo, || {
        plan::run(
            &args.repo,
            args.only.as_deref(),
            args.to.as_deref(),
            args.offline,
            args.json,
            args.rung.as_deref(),
            args.scan,
        )?;
        Ok(ExitCode::SUCCESS)
    })
}

fn run_locked(
    repo: &std::path::Path,
    operation: impl FnOnce() -> Result<ExitCode>,
) -> Result<ExitCode> {
    let _lock = state::lock::StateLock::acquire(repo)?;
    operation()
}
