//! A comparable version number for either ecosystem (PEP 440 or SemVer), with the grouping
//! (major, or runtime minor) that defines a rung.

use std::str::FromStr;

use crate::ecosystem::EcosystemKind;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Number {
    Node(semver::Version),
    Python(pep440_rs::Version),
}

impl Number {
    pub fn parse(ecosystem: EcosystemKind, text: &str) -> Option<Self> {
        match ecosystem {
            EcosystemKind::Node => {
                let version = semver::Version::parse(text.trim_start_matches('v')).ok()?;
                version.pre.is_empty().then_some(Self::Node(version))
            }
            EcosystemKind::Python => {
                let version = pep440_rs::Version::from_str(text).ok()?;
                (!version.any_prerelease() && !version.is_local()).then_some(Self::Python(version))
            }
        }
    }

    pub fn release(&self) -> Vec<u64> {
        match self {
            Self::Node(version) => vec![version.major, version.minor, version.patch],
            Self::Python(version) => version.release().to_vec(),
        }
    }

    pub fn epoch(&self) -> u64 {
        match self {
            Self::Node(_) => 0,
            Self::Python(version) => version.epoch(),
        }
    }

    pub fn group(&self, python_runtime: bool) -> (u64, u64, u64) {
        let release = self.release();
        (
            self.epoch(),
            release.first().copied().unwrap_or(0),
            if python_runtime {
                release.get(1).copied().unwrap_or(0)
            } else {
                0
            },
        )
    }

    pub fn text(&self) -> String {
        match self {
            Self::Node(version) => version.to_string(),
            Self::Python(version) => version.to_string(),
        }
    }
}
