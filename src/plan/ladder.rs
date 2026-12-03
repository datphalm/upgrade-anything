//! Build the rung ladder for one subject: the starting version, then the newest stable
//! release of each major (or runtime minor) up to the target.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};

use super::constraint::{Constraint, has_lower_bound};
use super::{Rung, StartingVersion};
use super::{selection::Subject, target};
use crate::ecosystem::EcosystemKind;
use crate::version::{SubjectKind, VersionCatalog, ecosystem_name, number::Number};

pub(super) fn build(
    subject: &Subject,
    catalog: &VersionCatalog,
    target: Option<&str>,
    qualified: bool,
) -> Result<(StartingVersion, Vec<Rung>)> {
    let versions = stable_versions(catalog);
    let python_runtime = subject.query.kind == SubjectKind::Runtime
        && subject.query.ecosystem == EcosystemKind::Python;
    let current = starting_version(subject, &versions, python_runtime)?;
    let limit = target
        .map(|text| target::resolve(subject, text, &versions))
        .transpose()?;
    validate_limit(subject, catalog, limit.as_ref(), &current, python_runtime)?;
    let groups = latest_per_group(
        subject,
        catalog,
        versions,
        &current,
        limit.as_ref(),
        python_runtime,
    );
    let starting = StartingVersion {
        query: subject.query.clone(),
        specs: subject.specs.clone(),
        version: current.text(),
    };
    let rungs = make_rungs(
        subject,
        catalog,
        groups.into_iter(),
        current,
        qualified,
        python_runtime,
    );
    Ok((starting, rungs))
}

fn stable_versions(catalog: &VersionCatalog) -> Vec<Number> {
    let mut versions: Vec<_> = catalog
        .versions
        .iter()
        .filter_map(|text| Number::parse(catalog.query.ecosystem, text))
        .collect();
    versions.sort();
    versions.dedup();
    versions
}

fn validate_limit(
    subject: &Subject,
    catalog: &VersionCatalog,
    limit: Option<&Number>,
    current: &Number,
    python_runtime: bool,
) -> Result<()> {
    if let Some(limit) = limit {
        ensure!(
            limit >= current,
            "--to would downgrade {} from {}",
            subject.query.selector(),
            current.text()
        );
        ensure!(
            eligible(subject, catalog, limit, python_runtime),
            "--to target is not an eligible runtime release"
        );
    }
    Ok(())
}

fn latest_per_group(
    subject: &Subject,
    catalog: &VersionCatalog,
    versions: Vec<Number>,
    current: &Number,
    limit: Option<&Number>,
    python_runtime: bool,
) -> Vec<Number> {
    let mut groups = BTreeMap::new();
    for version in versions {
        if &version > current
            && limit.is_none_or(|limit| &version <= limit)
            && eligible(subject, catalog, &version, python_runtime)
        {
            groups.insert(version.group(python_runtime), version);
        }
    }
    groups.into_values().collect()
}

fn starting_version(
    subject: &Subject,
    versions: &[Number],
    python_runtime: bool,
) -> Result<Number> {
    let constraints = subject
        .specs
        .iter()
        .map(|spec| Constraint::parse(subject.query.ecosystem, spec))
        .collect::<Result<Vec<_>>>()?;
    if let Some(installed) = &subject.installed_version
        && let Some(version) = installed_start(subject, installed, versions, &constraints)?
    {
        return Ok(version);
    }
    let matching: Vec<_> = versions
        .iter()
        .filter(|version| constraints.iter().all(|range| range.contains(version)))
        .collect();
    let first = if subject.specs.iter().any(|spec| has_lower_bound(spec)) {
        matching.first()
    } else {
        matching.last()
    }
    .context("no stable published version satisfies the current manifest constraints")?;
    let group = first.group(python_runtime);
    matching
        .iter()
        .rev()
        .find(|version| version.group(python_runtime) == group)
        .map(|version| (*version).clone())
        .context("no starting version")
}

/// The installed version starts the ladder when the manifest allows it. A bare requirement
/// has nothing else to go on, so an unpublished installed version is an error there; with a
/// constrained requirement it falls back to the manifest.
fn installed_start(
    subject: &Subject,
    installed: &str,
    versions: &[Number],
    constraints: &[Constraint],
) -> Result<Option<Number>> {
    let bare = subject
        .specs
        .iter()
        .all(|spec| matches!(spec.trim(), "" | "*"));
    let published = Number::parse(subject.query.ecosystem, installed)
        .filter(|version| versions.contains(version));
    let Some(version) = published else {
        ensure!(
            !bare,
            "installed version {installed} is not in the published stable versions"
        );
        return Ok(None);
    };
    Ok(constraints
        .iter()
        .all(|range| range.contains(&version))
        .then_some(version))
}

fn eligible(
    subject: &Subject,
    catalog: &VersionCatalog,
    version: &Number,
    python_runtime: bool,
) -> bool {
    if subject.query.kind == SubjectKind::Package {
        return true;
    }
    let (_, major, _) = version.group(python_runtime);
    if python_runtime {
        major == 3
    } else {
        catalog.lts_majors.contains(&major)
    }
}

fn make_rungs(
    subject: &Subject,
    catalog: &VersionCatalog,
    versions: impl Iterator<Item = Number>,
    mut current: Number,
    qualified: bool,
    python_runtime: bool,
) -> Vec<Rung> {
    versions
        .map(|version| {
            let rung = Rung {
                id: rung_id(subject, &version, qualified, python_runtime),
                query: subject.query.clone(),
                from: current.text(),
                to: version.text(),
                release_notes_url: notes_url(subject, catalog, &version),
            };
            current = version;
            rung
        })
        .collect()
}

fn rung_id(subject: &Subject, version: &Number, qualified: bool, python_runtime: bool) -> String {
    let (epoch, major, minor) = version.group(python_runtime);
    let suffix = if python_runtime {
        format!("{major}.{minor}")
    } else if epoch > 0 {
        format!("{epoch}!{major}")
    } else {
        major.to_string()
    };
    let name = if qualified && subject.query.kind == SubjectKind::Package {
        // Colons work in selectors but Git forbids them in branch names.
        format!(
            "{}/{}",
            ecosystem_name(subject.query.ecosystem),
            subject.query.name
        )
    } else {
        subject.query.name.clone()
    };
    format!("{name}@{suffix}")
}

fn notes_url(subject: &Subject, catalog: &VersionCatalog, version: &Number) -> Option<String> {
    if subject.query.kind == SubjectKind::Package {
        return catalog.release_notes_url.clone();
    }
    Some(match subject.query.ecosystem {
        EcosystemKind::Node => format!("https://nodejs.org/en/blog/release/v{}", version.text()),
        EcosystemKind::Python => format!(
            "https://docs.python.org/3/whatsnew/{}.{}.html",
            version.group(true).1,
            version.group(true).2
        ),
    })
}
