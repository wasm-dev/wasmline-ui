//! Compatibility entry points for the catalog, profile identity, compiler lock and targets.
//! Published resource bytes and the profile-ID algorithm are kept in their owning modules.

mod catalog;
mod lock;
mod profile;
mod target;

pub use catalog::*;
pub use lock::*;
pub use profile::*;
pub use target::*;

use thiserror::Error;

pub const BUNDLED_CATALOG_JSON: &str = include_str!("../resources/aot-compatibility.json");
pub const BUNDLED_LOCK_JSON: &str = include_str!("../resources/aot-compatibility-lock.json");

#[derive(Debug, Error)]
pub enum AotError {
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Message(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use wasmline_ui_proto::{ArtifactFormat, EngineKind};

    #[test]
    fn bundled_profile_ids_match_canonical_digest() {
        let lock = bundled_lock().unwrap();
        for profile in &lock.profiles {
            assert_eq!(compute_profile_id(profile), profile.id);
        }
    }

    #[test]
    fn resolves_current_generation() {
        let lock = bundled_lock().unwrap();
        let resolved = resolve_profiles(&lock, &["current".into()], &BTreeSet::new()).unwrap();
        assert_eq!(resolved.generations, vec![1]);
        assert_eq!(resolved.profiles.len(), 2);
    }

    #[test]
    fn target_normalization_matches_wasmline() {
        let targets = create_targets(&["pulley64".into(), "x86_64-linux".into()]).unwrap();
        assert_eq!(targets[0].artifact_backend, EngineKind::Pulley);
        assert_eq!(targets[1].format, ArtifactFormat::Cwasm);
    }

    #[test]
    fn version_comparison_orders_alpha_beta_rc_and_stable() {
        assert!(compare_wasmline_versions("1.0.0-alpha1", "1.0.0-beta1") < 0);
        assert!(compare_wasmline_versions("1.0.0-beta2", "1.0.0-rc1") < 0);
        assert!(compare_wasmline_versions("1.0.0-rc1", "1.0.0-rc2") < 0);
        assert!(compare_wasmline_versions("1.0.0-rc1", "1.0.0") < 0);
        assert_eq!(compare_wasmline_versions("1.0.0", "1.0.0"), 0);
        assert!(compare_wasmline_versions("1.0.1", "1.0.0") > 0);
    }

    #[test]
    fn resolve_selection_handles_half_open_range_boundaries_and_anchors() {
        let catalog = AotCompatibilityCatalog {
            schema_version: 1,
            current_wasmline_version: "2.1.0".into(),
            minimum_supported_wasmline_version: "1.0.0".into(),
            ranges: vec![
                AotReleaseRange {
                    aot_generation: 1,
                    from_wasmline_version: "1.0.0".into(),
                    wasmtime_distribution_version: "d1".into(),
                    changed_backends: vec![],
                    profile_ids_by_backend: Default::default(),
                },
                AotReleaseRange {
                    aot_generation: 2,
                    from_wasmline_version: "2.0.0".into(),
                    wasmtime_distribution_version: "d2".into(),
                    changed_backends: vec![],
                    profile_ids_by_backend: Default::default(),
                },
            ],
        };
        // Starting exactly at 2.0.0 must NOT include generation 1 (which ended before 2.0.0).
        assert_eq!(resolve_selection(&catalog, &["2.0.0..2.1.0".into()]).unwrap(), vec![2]);
        assert_eq!(resolve_selection(&catalog, &["1.5.0..2.0.0".into()]).unwrap(), vec![1, 2]);
        assert_eq!(resolve_selection(&catalog, &["all".into()]).unwrap(), vec![1, 2]);
        assert_eq!(resolve_selection(&catalog, &["earliest".into()]).unwrap(), vec![1]);
        assert_eq!(resolve_selection(&catalog, &["latest:before=1".into()]).unwrap(), vec![1, 2]);
    }

    #[test]
    fn targets_reject_ios_cranelift_and_duplicates() {
        assert!(create_targets(&["aarch64-ios".into()]).is_err());
        assert!(create_targets(&["armv7-android".into()]).is_err());
        assert!(create_targets(&["x86_64-linux".into(), "x86_64-unknown-linux-gnu".into()]).is_err());
    }
}
