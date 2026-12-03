//! `plan`: detect the inventory, resolve version catalogs, build and order the rungs, and
//! save `.upgrade/plan.json`.

pub(crate) mod constraint;
mod installed;
mod ladder;
mod selection;
mod target;

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::ecosystem::{self, Inventory};
use crate::state::{self, StatePaths};
use crate::style;
use crate::version::{
    CachedSource, RegistrySource, SubjectKind, VersionCatalog, VersionQuery, VersionSource,
};

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct Plan {
    pub schema: String,
    pub inventory: Inventory,
    pub starting_versions: Vec<StartingVersion>,
    pub rungs: Vec<Rung>,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct StartingVersion {
    pub query: VersionQuery,
    pub specs: Vec<String>,
    pub version: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Rung {
    pub id: String,
    pub query: VersionQuery,
    pub from: String,
    pub to: String,
    pub release_notes_url: Option<String>,
}

pub fn run(
    repo: &Path,
    only: Option<&str>,
    to: Option<&str>,
    offline: bool,
    json: bool,
    rung_id: Option<&str>,
    scan_usage: bool,
) -> Result<()> {
    if scan_usage {
        anyhow::ensure!(
            only.is_none() && to.is_none(),
            "--only and --to cannot be combined with --scan"
        );
        return run_scan(repo, rung_id, json);
    }
    anyhow::ensure!(rung_id.is_none(), "--rung requires --scan");
    let plan = create(repo, only, to, offline)?;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&plan).context("serializing plan")?
        );
    } else {
        anstream::print!("{}", table(&plan));
    }
    Ok(())
}

pub(crate) fn create(
    repo: &Path,
    only: Option<&str>,
    to: Option<&str>,
    offline: bool,
) -> Result<Plan> {
    let paths = StatePaths::new(repo);
    let mut source = CachedSource::new(&paths.cache, RegistrySource::default(), offline);
    let inventory = ecosystem::detect(repo)?;
    let mut selection = selection::select(&inventory, only, to)?;
    installed::apply(repo, &mut selection.subjects)?;
    let plan = build_selected(inventory, selection, &mut source)?;
    state::write_json(paths.plan, &plan)?;
    Ok(plan)
}

fn run_scan(repo: &Path, rung_id: Option<&str>, json: bool) -> Result<()> {
    let paths = StatePaths::new(repo);
    let plan: Plan = state::read_json(&paths.plan).context("reading upgrade plan")?;
    anyhow::ensure!(
        plan.schema == "upgrade-anything/plan@1",
        "unsupported plan schema"
    );
    let rung = plan
        .rungs
        .iter()
        .find(|rung| Some(rung.id.as_str()) == rung_id)
        .with_context(|| format!("rung `{}` is not in the plan", rung_id.unwrap_or("")))?;
    crate::state::runs::validate_rung_id(&rung.id)?;
    let worktree = paths.worktree(&rung.id);
    let scan_repo = if worktree.is_dir() {
        worktree.as_path()
    } else {
        repo
    };
    let report = crate::scan::run(scan_repo, rung)?;
    crate::scan::print_report(&report, json)
}

#[cfg(test)]
fn build(
    inventory: Inventory,
    only: Option<&str>,
    to: Option<&str>,
    source: &mut dyn VersionSource,
) -> Result<Plan> {
    let selection = selection::select(&inventory, only, to)?;
    build_selected(inventory, selection, source)
}

fn build_selected(
    inventory: Inventory,
    selection: selection::Selection,
    source: &mut dyn VersionSource,
) -> Result<Plan> {
    let catalogs = resolve(&selection.subjects, source)?;
    assemble(inventory, selection, catalogs)
}

fn resolve(
    subjects: &[selection::Subject],
    source: &mut dyn VersionSource,
) -> Result<BTreeMap<VersionQuery, VersionCatalog>> {
    for subject in subjects {
        for spec in &subject.specs {
            constraint::Constraint::parse(subject.query.ecosystem, spec).with_context(|| {
                format!("reading {} constraint {spec}", subject.query.selector())
            })?;
        }
    }
    let mut catalogs = BTreeMap::new();
    for subject in subjects {
        let mut catalog = source.versions(&subject.query)?;
        catalog.normalize(&subject.query)?;
        catalogs.insert(subject.query.clone(), catalog);
    }
    Ok(catalogs)
}

fn assemble(
    inventory: Inventory,
    mut selection: selection::Selection,
    catalogs: BTreeMap<VersionQuery, VersionCatalog>,
) -> Result<Plan> {
    selection.subjects.sort_by_key(|subject| {
        (
            subject.query.kind,
            dependent_count(&subject.query, &catalogs),
            subject.query.name.clone(),
            subject.query.ecosystem,
        )
    });
    let mut plan = Plan {
        schema: "upgrade-anything/plan@1".to_owned(),
        inventory,
        starting_versions: Vec::new(),
        rungs: Vec::new(),
    };
    for subject in &selection.subjects {
        let target = selection
            .target
            .as_ref()
            .filter(|(query, _)| query == &subject.query)
            .map(|(_, version)| version.as_str());
        let qualified = selection.qualified_names.contains(&subject.query.name);
        let catalog = catalogs
            .get(&subject.query)
            .context("missing resolved version catalog")?;
        let (starting, rungs) = ladder::build(subject, catalog, target, qualified)
            .with_context(|| format!("building ladder for {}", subject.query.selector()))?;
        plan.starting_versions.push(starting);
        plan.rungs.extend(rungs);
    }
    Ok(plan)
}

fn dependent_count(
    query: &VersionQuery,
    catalogs: &BTreeMap<VersionQuery, VersionCatalog>,
) -> usize {
    if query.kind == SubjectKind::Runtime {
        return 0;
    }
    catalogs
        .iter()
        .filter(|(other, catalog)| {
            other.kind == SubjectKind::Package
                && other.ecosystem == query.ecosystem
                && *other != query
                && catalog.dependencies.contains(&query.name)
        })
        .count()
}

pub fn table(plan: &Plan) -> String {
    if plan.rungs.is_empty() {
        return if plan.inventory.ecosystems.is_empty() {
            "No upgrades planned: no pyproject.toml, requirements*.txt, setup.py, setup.cfg or package.json was found here.\n".to_owned()
        } else {
            "No upgrades planned: nothing newer was found for the detected dependencies.\n"
                .to_owned()
        };
    }
    let header = format!("{:<30} {:<18} {:<18} RELEASE NOTES", "RUNG", "FROM", "TO");
    let mut output = format!("{}\n", style::paint(style::DIM, header));
    for rung in &plan.rungs {
        let notes = rung.release_notes_url.as_deref().unwrap_or("-");
        output.push_str(&format!(
            "{:<30} {:<18} {:<18} {}\n",
            rung.id,
            rung.from,
            rung.to,
            style::paint(style::DIM, notes)
        ));
    }
    output
}

#[cfg(test)]
mod tests;
