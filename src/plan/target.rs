//! Resolve a target such as `django@5` or `react@19.1` to an exact published version.

use anyhow::{Context, Result};

use super::selection::Subject;
use crate::ecosystem::EcosystemKind;
use crate::version::number::Number;

pub(super) fn resolve(subject: &Subject, text: &str, versions: &[Number]) -> Result<Number> {
    let (parsed, precision) = parse(subject.query.ecosystem, text)?;
    versions
        .iter()
        .rev()
        .find(|version| {
            if let Some(precision) = precision {
                version.epoch() == parsed.epoch()
                    && version.release().get(..precision) == parsed.release().get(..precision)
            } else {
                **version == parsed
            }
        })
        .cloned()
        .context("--to version is not available in the version source")
}

fn parse(ecosystem: EcosystemKind, text: &str) -> Result<(Number, Option<usize>)> {
    let core = text.trim_start_matches('v');
    let release = if ecosystem == EcosystemKind::Python {
        core.split_once('!').map_or(core, |(_, release)| release)
    } else {
        core
    };
    let parts = release.split('.').collect::<Vec<_>>();
    let prefix = parts.len() < 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()));
    let normalized = if ecosystem == EcosystemKind::Node && parts.len() < 3 {
        let mut parts = parts.clone();
        while parts.len() < 3 {
            parts.push("0");
        }
        parts.join(".")
    } else {
        core.to_owned()
    };
    let parsed =
        Number::parse(ecosystem, &normalized).context("--to must be a stable release version")?;
    Ok((parsed, prefix.then_some(parts.len())))
}
