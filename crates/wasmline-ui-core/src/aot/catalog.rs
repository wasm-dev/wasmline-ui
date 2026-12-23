use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use wasmline_ui_proto::EngineKind;

use super::AotError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AotCompatibilityCatalog {
    pub schema_version: u32,
    pub current_wasmline_version: String,
    pub minimum_supported_wasmline_version: String,
    pub ranges: Vec<AotReleaseRange>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AotReleaseRange {
    pub from_wasmline_version: String,
    pub aot_generation: u32,
    pub wasmtime_distribution_version: String,
    pub changed_backends: Vec<EngineKind>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub profile_ids_by_backend: BTreeMap<EngineKind, String>,
}

pub fn validate_catalog(catalog: &AotCompatibilityCatalog) -> Result<(), AotError> {
    if catalog.ranges.is_empty() {
        return Err(AotError::Message("catalog has no ranges".into()));
    }
    let mut previous: Option<&str> = None;
    for (index, range) in catalog.ranges.iter().enumerate() {
        if range.aot_generation != (index + 1) as u32 {
            return Err(AotError::Message(
                "AOT generations must start at 1 and increase without gaps".into(),
            ));
        }
        if let Some(prev) = previous {
            if compare_wasmline_versions(prev, &range.from_wasmline_version) >= 0 {
                return Err(AotError::Message(
                    "AOT range starts must be strictly increasing".into(),
                ));
            }
        }
        previous = Some(&range.from_wasmline_version);
    }
    Ok(())
}

pub fn compare_wasmline_versions(left: &str, right: &str) -> i32 {
    let parse = |value: &str| -> (Vec<u64>, u8, u64) {
        let (base, suffix) = value.split_once('-').unwrap_or((value, ""));
        let parts = base
            .split('.')
            .map(|part| part.parse::<u64>().unwrap_or(0))
            .collect::<Vec<_>>();
        let (stage, number) = if suffix.is_empty() {
            (3u8, 0u64)
        } else if let Some(rest) = suffix.strip_prefix("alpha") {
            (0u8, rest.trim_start_matches('.').parse().unwrap_or(0))
        } else if let Some(rest) = suffix.strip_prefix("beta") {
            (1u8, rest.trim_start_matches('.').parse().unwrap_or(0))
        } else if let Some(rest) = suffix.strip_prefix("rc") {
            (2u8, rest.trim_start_matches('.').parse().unwrap_or(0))
        } else {
            (2u8, 0)
        };
        (parts, stage, number)
    };
    let (lp, ls, ln) = parse(left);
    let (rp, rs, rn) = parse(right);
    for index in 0..lp.len().max(rp.len()) {
        let a = lp.get(index).copied().unwrap_or(0);
        let b = rp.get(index).copied().unwrap_or(0);
        if a != b {
            return if a < b { -1 } else { 1 };
        }
    }
    if ls != rs {
        return if ls < rs { -1 } else { 1 };
    }
    if ln != rn {
        return if ln < rn { -1 } else { 1 };
    }
    0
}

/// Returns the 1-based generation whose range contains a concrete wasmline version.
pub fn generation_for_version(
    catalog: &AotCompatibilityCatalog,
    version: &str,
) -> Result<u32, AotError> {
    for (index, range) in catalog.ranges.iter().enumerate() {
        let next_start = catalog.ranges.get(index + 1).map(|r| r.from_wasmline_version.as_str());
        let after_start = compare_wasmline_versions(version, &range.from_wasmline_version) >= 0;
        let before_next = next_start
            .map(|next| compare_wasmline_versions(version, next) < 0)
            .unwrap_or(true);
        if after_start && before_next {
            return Ok(range.aot_generation);
        }
    }
    Err(AotError::Message(format!(
        "version '{version}' is outside the catalog range"
    )))
}

/// Resolves the AOT generation selection strategies shared with the Gradle/CLI selector.
pub fn resolve_selection(
    catalog: &AotCompatibilityCatalog,
    strategies: &[String],
) -> Result<Vec<u32>, AotError> {
    validate_catalog(catalog)?;
    if catalog.ranges.is_empty() {
        return Err(AotError::Message("catalog has no ranges".into()));
    }
    let mut selected = BTreeSet::new();
    let effective: Vec<String> = if strategies.is_empty() {
        vec!["current".to_string()]
    } else {
        strategies
            .iter()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .collect()
    };
    if effective.is_empty() {
        selected.insert(catalog.ranges.last().unwrap().aot_generation);
    }
    for strategy in effective {
        match strategy.as_str() {
            "current" | "latest" => {
                selected.insert(catalog.ranges.last().unwrap().aot_generation);
            }
            "earliest" => {
                selected.insert(catalog.ranges.first().unwrap().aot_generation);
            }
            "all" => {
                for range in &catalog.ranges {
                    selected.insert(range.aot_generation);
                }
            }
            other if other.contains("..") => {
                let (min, max) = other.split_once("..").unwrap_or((other, other));
                let interval_start = if min.is_empty() {
                    catalog.minimum_supported_wasmline_version.clone()
                } else {
                    min.to_string()
                };
                let interval_end = if max.is_empty() {
                    catalog.current_wasmline_version.clone()
                } else {
                    max.to_string()
                };
                for index in 0..catalog.ranges.len() {
                    let range = &catalog.ranges[index];
                    let range_start = range.from_wasmline_version.as_str();
                    let next_start = catalog
                        .ranges
                        .get(index + 1)
                        .map(|next| next.from_wasmline_version.as_str());
                    let after_start = compare_wasmline_versions(range_start, &interval_end) <= 0;
                    let before_end = match next_start {
                        // Ranges with a successor are half-open [range_start, next_start).
                        Some(next) => compare_wasmline_versions(next, &interval_start) > 0,
                        None => {
                            compare_wasmline_versions(
                                &catalog.current_wasmline_version,
                                &interval_start,
                            ) >= 0
                        }
                    };
                    if after_start && before_end {
                        selected.insert(range.aot_generation);
                    }
                }
            }
            other if other.contains(':') => {
                let parts = other.split(':').collect::<Vec<_>>();
                let anchor = match parts.first().copied().unwrap_or("current") {
                    "latest" => catalog.ranges.len() - 1,
                    "earliest" => 0,
                    _ => catalog.ranges.len() - 1,
                };
                let mut before = 0usize;
                let mut after = 0usize;
                for part in parts.iter().skip(1) {
                    if let Some(value) = part.strip_prefix("before=") {
                        before = value.parse().unwrap_or(0);
                    } else if let Some(value) = part.strip_prefix("after=") {
                        after = value.parse().unwrap_or(0);
                    } else if let Ok(value) = part.parse::<usize>() {
                        after = value;
                    }
                }
                let start = anchor.saturating_sub(before);
                let end = (anchor + after).min(catalog.ranges.len() - 1);
                for range in catalog.ranges.iter().take(end + 1).skip(start) {
                    selected.insert(range.aot_generation);
                }
            }
            version => {
                let generation = generation_for_version(catalog, version)?;
                selected.insert(generation);
            }
        }
    }
    if selected.is_empty() {
        return Err(AotError::Message(format!(
            "AOT selection {:?} resolved to no generation",
            strategies
        )));
    }
    Ok(selected.into_iter().collect())
}
