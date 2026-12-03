//! Version constraints from manifests (PEP 440, Poetry caret/tilde, npm ranges) normalized
//! into ranges the ladder can test versions against.

use std::str::FromStr;

use anyhow::{Context, Result, ensure};

use crate::ecosystem::EcosystemKind;
use crate::version::number::Number;

pub(crate) enum Constraint {
    Node(node_semver::Range),
    Python(Vec<pep440_rs::VersionSpecifiers>),
}

impl Constraint {
    pub fn parse(ecosystem: EcosystemKind, spec: &str) -> Result<Self> {
        match ecosystem {
            EcosystemKind::Node => {
                let spec = if spec == "latest" { "*" } else { spec };
                Ok(Self::Node(
                    spec.parse().context("invalid npm version range")?,
                ))
            }
            EcosystemKind::Python => {
                let spec = python_spec(spec)?;
                let ranges = spec
                    .split("||")
                    .map(|part| {
                        python_range(part.trim())?
                            .parse()
                            .context("invalid Python version range")
                    })
                    .collect::<Result<Vec<_>>>()?;
                Ok(Self::Python(ranges))
            }
        }
    }

    pub fn contains(&self, version: &Number) -> bool {
        match (self, version) {
            (Self::Node(range), Number::Node(version)) => {
                node_semver::Version::parse(version.to_string())
                    .is_ok_and(|version| version.satisfies(range))
            }
            (Self::Python(ranges), Number::Python(version)) => {
                ranges.iter().any(|range| range.contains(version))
            }
            _ => false,
        }
    }
}

pub(super) fn has_lower_bound(spec: &str) -> bool {
    let spec = python_spec(spec).unwrap_or(spec);
    spec.split("||").all(|alternative| {
        let mut previous = "";
        for token in alternative.split([',', ' ', '\t', '(', ')']) {
            if token.chars().any(|c| c.is_ascii_digit())
                && !token.starts_with(['<', '!'])
                && !matches!(previous, "<" | "<=" | "!=")
            {
                return true;
            }
            if !token.is_empty() {
                previous = token;
            }
        }
        false
    })
}

fn python_spec(spec: &str) -> Result<&str> {
    let spec = spec.split(';').next().unwrap_or("").trim();
    let spec = if spec.starts_with('[') {
        spec.split_once(']')
            .context("unclosed Python dependency extras")?
            .1
            .trim()
    } else {
        spec
    };
    let spec = spec.trim_start_matches('(').trim_end_matches(')').trim();
    ensure!(
        !spec.starts_with('@') && !spec.starts_with('{'),
        "non-registry Python dependency has no version ladder; select registry packages with --only"
    );
    Ok(spec)
}

fn python_range(spec: &str) -> Result<String> {
    spec.split(',')
        .map(|part| python_comparator(part.trim()))
        .collect::<Result<Vec<_>>>()
        .map(|parts| parts.join(","))
}

fn python_comparator(spec: &str) -> Result<String> {
    if matches!(spec, "*" | "") {
        return Ok(String::new());
    }
    if let Some(lower) = spec.strip_prefix('^') {
        return poetry_range(lower, true);
    }
    if let Some(lower) = spec
        .strip_prefix('~')
        .filter(|lower| !lower.starts_with('='))
    {
        return poetry_range(lower, false);
    }
    if spec.starts_with(|c: char| c.is_ascii_digit()) {
        return Ok(format!("=={spec}"));
    }
    Ok(spec.to_owned())
}

fn poetry_range(lower: &str, caret: bool) -> Result<String> {
    let version = pep440_rs::Version::from_str(lower.trim()).context("invalid Poetry range")?;
    let release = version.release();
    let index = if caret {
        release
            .iter()
            .position(|part| *part != 0)
            .unwrap_or(release.len().saturating_sub(1))
    } else {
        usize::from(release.len() > 1)
    };
    let mut upper = release[..=index].to_vec();
    upper[index] = upper[index]
        .checked_add(1)
        .context("Poetry version bound overflow")?;
    let upper = upper
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(".");
    let epoch = if version.epoch() == 0 {
        String::new()
    } else {
        format!("{}!", version.epoch())
    };
    Ok(format!(">={version},<{epoch}{upper}"))
}
