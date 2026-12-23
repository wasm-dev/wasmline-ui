//! Stable manifest API: canonical ordering/encoding, validation and signing are separate.
//! Protobuf tags, format versions and domain-separated signature bytes are unchanged.

mod canonical;
mod codec;
mod signing;
mod validation;

pub use canonical::{canonicalize_manifest, target_format_name, target_key, target_label};
pub use codec::{decode_envelope, decode_signed_manifest, encode_manifest_canonical};
pub use signing::{
    inspect_signature, keypair_from_seed, parse_private_key, public_key_hex, sign_manifest,
    signing_message, validate_public_key_hex, verify_signature, SignatureInspection,
};
pub use validation::{validate_envelope, validate_manifest};

use thiserror::Error;
use wasmline_ui_proto::{RuntimeContract, WasmlineManifest};

pub const CURRENT_FORMAT_VERSION: i32 = 2;
pub const SIGNATURE_ALGORITHM: &str = "Ed25519";
pub const SIGNATURE_SIZE_BYTES: usize = 64;
pub const SIGNING_DOMAIN: &[u8] = b"wasmline.manifest\0";
pub const MAX_MANIFEST_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_PAYLOAD_BYTES: usize = 1024 * 1024;

#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("invalid manifest protobuf: {0}")]
    Decode(#[from] prost::DecodeError),
    #[error("{0}")]
    Validation(String),
    #[error("invalid signing key: {0}")]
    Key(String),
    #[error("invalid signature: {0}")]
    Signature(String),
}

impl ManifestError {
    fn validation(message: impl Into<String>) -> Self {
        ManifestError::Validation(message.into())
    }
}

pub fn empty_manifest() -> WasmlineManifest {
    WasmlineManifest {
        plugin_id: String::new(),
        version: String::new(),
        version_code: 0,
        display_name: None,
        author: None,
        description: None,
        icon_url: None,
        home_page_url: None,
        build_timestamp: 0,
        metadata: std::collections::HashMap::new(),
        runtime_contract: Some(RuntimeContract {
            execution_model: 0,
            invocation_protocol: 0,
            export_name: None,
            contract_metadata: std::collections::HashMap::new(),
            raw_abi: None,
        }),
        aot_compatibility_profiles: Vec::new(),
        artifact_targets: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use prost::Message;
    use wasmline_ui_proto::{ArtifactTarget, ArtifactVariant, SignedManifestEnvelope};

    #[test]
    fn signing_domains_preserve_format_one_and_two_bytes() {
        let payload = b"payload";
        let expected_v1 = [SIGNING_DOMAIN, &[0, 0, 0, 1], payload].concat();
        assert_eq!(signing_message(1, Some("ignored"), payload), expected_v1);
        let expected_v2 = [SIGNING_DOMAIN, &[0, 0, 0, 2], &[0, 0, 0, 2], "é".as_bytes(), payload].concat();
        assert_eq!(signing_message(2, Some("é"), payload), expected_v2);
    }

    #[test]
    fn canonical_codec_preserves_tags_and_explicit_zero_values() {
        assert_eq!(encode_manifest_canonical(&empty_manifest()), vec![
            0x0a, 0, 0x12, 0, 0x18, 0, 0x50, 0, 0x6a, 4, 8, 0, 0x10, 0,
        ]);
    }

    #[test]
    fn canonical_payload_is_independent_of_map_and_variant_order() {
        let mut left = empty_manifest();
        left.metadata.insert("z".into(), "last".into());
        left.metadata.insert("a".into(), "first".into());
        left.artifact_targets.push(ArtifactTarget {
            format: 2, operating_system: None, architecture: Some("pulley64".into()),
            pointer_width: Some(64), cpu_feature_profile: None,
            variants: vec![
                ArtifactVariant { aot_compatibility_profile_ids: vec!["b".into(), "a".into()], sha256: "digest".into(), size_bytes: 1 },
                ArtifactVariant { aot_compatibility_profile_ids: vec!["a".into()], sha256: "digest".into(), size_bytes: 1 },
            ],
        });
        let mut right = left.clone();
        right.metadata.clear();
        right.metadata.insert("a".into(), "first".into());
        right.metadata.insert("z".into(), "last".into());
        right.artifact_targets[0].variants.reverse();
        assert_eq!(encode_manifest_canonical(&left), encode_manifest_canonical(&right));
        let canonical = canonicalize_manifest(left);
        assert_eq!(canonical.artifact_targets[0].variants.len(), 1);
        assert_eq!(canonical.artifact_targets[0].variants[0].aot_compatibility_profile_ids, vec!["a", "b"]);
        assert_eq!(canonicalize_manifest(canonical.clone()), canonical);
    }

    #[test]
    fn legacy_envelope_restores_omitted_signature_algorithm() {
        let envelope = SignedManifestEnvelope {
            signature: vec![0; 64], algorithm: String::new(), public_key_id: None,
            format_version: 1, payload: vec![1],
        };
        let decoded = decode_envelope(&envelope.encode_to_vec()).unwrap();
        assert_eq!(decoded.algorithm, SIGNATURE_ALGORITHM);
        assert!(validate_envelope(&decoded).is_ok());
    }

    #[test]
    fn signing_roundtrip_verifies() {
        let mut manifest = empty_manifest();
        manifest.plugin_id = "demo.plugin".into();
        manifest.version = "1.0.0".into();
        manifest.version_code = 1;
        manifest.build_timestamp = 1;
        manifest.aot_compatibility_profiles.push(wasmline_ui_proto::AotCompatibilityProfile {
            id: format!("sha256:{}", "a".repeat(64)),
            artifact_backend: 0,
            wasmtime_version: "50.0.1".into(),
            wasmtime_distribution_version: "50.0.1.1".into(),
            compile_profile_schema_version: 1,
        });
        manifest.artifact_targets.push(ArtifactTarget {
            format: 1,
            operating_system: Some("linux".into()),
            architecture: Some("x86_64".into()),
            pointer_width: Some(64),
            cpu_feature_profile: Some("baseline-v1".into()),
            variants: vec![ArtifactVariant {
                aot_compatibility_profile_ids: vec![format!("sha256:{}", "a".repeat(64))],
                sha256: "b".repeat(64),
                size_bytes: 42,
            }],
        });
        let private_key = "11".repeat(32);
        let bytes = sign_manifest(&manifest, &private_key, Some("test-key")).unwrap();
        let (envelope, decoded) = decode_signed_manifest(&bytes).unwrap();
        let public = public_key_hex(&private_key).unwrap();
        assert!(verify_signature(&envelope, &public).unwrap());
        assert_eq!(decoded.plugin_id, "demo.plugin");
        assert_eq!(
            inspect_signature(&envelope, &[public]).status,
            "valid"
        );
    }
}
