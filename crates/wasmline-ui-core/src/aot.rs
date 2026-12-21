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
}
