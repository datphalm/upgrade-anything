//! Static scan of how the project uses the upgraded package: imported symbols, call sites
//! and uses at risk, for the agent task and the report.

mod node;
mod python;

use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::ecosystem::EcosystemKind;
use crate::plan::Rung;
use crate::process::Cancellation;
use crate::state::Canonical;
use crate::version::SubjectKind;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct UsageScan {
    pub schema: String,
    pub rung: String,
    pub package: String,
    pub target_version: String,
    pub detected_version: Option<String>,
    pub coverage: ScanCoverage,
    pub uses: Vec<SymbolUse>,
    pub at_risk: Vec<AtRiskUse>,
    pub parse_errors: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ScanCoverage {
    pub uses: usize,
    pub resolved: usize,
    pub unresolved: usize,
    pub parse_errors: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SymbolUse {
    pub file: String,
    pub line: usize,
    pub module: String,
    pub symbol: Option<String>,
    pub status: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AtRiskUse {
    pub file: String,
    pub line: usize,
    pub symbol: String,
    pub reason: String,
}

#[derive(Deserialize)]
struct RawScan {
    uses: Vec<RawUse>,
    parse_errors: Vec<String>,
    detected_version: Option<String>,
}

#[derive(Deserialize)]
struct RawUse {
    file: String,
    line: usize,
    module: String,
    symbol: Option<String>,
    available: Option<bool>,
}

pub fn run(repo: &Path, rung: &Rung) -> Result<UsageScan> {
    run_cancellable(repo, rung, &Cancellation::default())
}

pub(crate) fn run_cancellable(
    repo: &Path,
    rung: &Rung,
    cancellation: &Cancellation,
) -> Result<UsageScan> {
    ensure!(
        rung.query.kind == SubjectKind::Package,
        "runtime rungs have no package usage scan"
    );
    let repo = repo
        .canonical()
        .with_context(|| format!("resolving scan repository {}", repo.display()))?;
    let raw = match rung.query.ecosystem {
        EcosystemKind::Python => python::scan(&repo, &rung.query.name, &rung.to, cancellation)?,
        EcosystemKind::Node => node::scan(&repo, &rung.query.name, &rung.to, cancellation)?,
    };
    Ok(build_report(rung, raw))
}

fn build_report(rung: &Rung, raw: RawScan) -> UsageScan {
    let mut uses = Vec::new();
    let mut at_risk = Vec::new();
    let mut resolved = 0;
    let mut unresolved = raw.parse_errors.len();
    for usage in raw.uses {
        let (symbol_use, risk, is_resolved, is_unresolved) = classify_use(rung, usage);
        resolved += usize::from(is_resolved);
        unresolved += usize::from(is_unresolved);
        uses.push(symbol_use);
        at_risk.extend(risk);
    }
    sort_report_entries(&mut uses, &mut at_risk);
    let parse_errors = raw.parse_errors;
    UsageScan {
        schema: "upgrade-anything/scan@1".to_owned(),
        rung: rung.id.clone(),
        package: rung.query.name.clone(),
        target_version: rung.to.clone(),
        detected_version: raw.detected_version,
        coverage: ScanCoverage {
            uses: uses.len(),
            resolved,
            unresolved,
            parse_errors: parse_errors.len(),
        },
        uses,
        at_risk,
        parse_errors,
    }
}

fn classify_use(rung: &Rung, usage: RawUse) -> (SymbolUse, Option<AtRiskUse>, bool, bool) {
    let (status, is_resolved, is_unresolved) = match usage.available {
        Some(true) => ("available", true, false),
        Some(false) => ("at-risk", true, false),
        None => ("unresolved", false, true),
    };
    let risk = if status == "at-risk" {
        let symbol = usage.symbol.as_deref().unwrap_or(&usage.module);
        Some(AtRiskUse {
            file: usage.file.clone(),
            line: usage.line,
            symbol: symbol.to_owned(),
            reason: format!(
                "{symbol} is not exported by {}@{}",
                rung.query.name, rung.to
            ),
        })
    } else {
        None
    };
    (
        SymbolUse {
            file: usage.file,
            line: usage.line,
            module: usage.module,
            symbol: usage.symbol,
            status: status.to_owned(),
        },
        risk,
        is_resolved,
        is_unresolved,
    )
}

fn sort_report_entries(uses: &mut [SymbolUse], at_risk: &mut [AtRiskUse]) {
    uses.sort_by(|left, right| {
        (&left.file, left.line, &left.module, &left.symbol).cmp(&(
            &right.file,
            right.line,
            &right.module,
            &right.symbol,
        ))
    });
    at_risk.sort_by(|left, right| {
        (&left.file, left.line, &left.symbol).cmp(&(&right.file, right.line, &right.symbol))
    });
}

pub fn print_report(report: &UsageScan, json: bool) -> Result<()> {
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(report).context("serializing usage scan")?
        );
    } else {
        print!("{}", report.human_summary());
    }
    Ok(())
}

impl UsageScan {
    pub fn human_summary(&self) -> String {
        let detected = self.detected_version.as_deref().unwrap_or("unavailable");
        let mut output = format!(
            "{}@{} usage scan (installed: {detected})\nCoverage: {} uses, {} resolved, {} unresolved, {} parse errors\n",
            self.package,
            self.target_version,
            self.coverage.uses,
            self.coverage.resolved,
            self.coverage.unresolved,
            self.coverage.parse_errors
        );
        if self.at_risk.is_empty() {
            output.push_str("At-risk symbols: none detected.\n");
        } else {
            output.push_str("At-risk symbols:\n");
            for usage in &self.at_risk {
                output.push_str(&format!(
                    "- {}:{} {} — {}\n",
                    usage.file, usage.line, usage.symbol, usage.reason
                ));
            }
        }
        for error in &self.parse_errors {
            output.push_str(&format!("- unresolved source: {error}\n"));
        }
        output
    }
}

#[cfg(test)]
mod tests;
