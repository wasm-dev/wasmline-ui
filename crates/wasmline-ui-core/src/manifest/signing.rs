use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use prost::Message;
use serde::{Deserialize, Serialize};
use wasmline_ui_proto::{SignedManifestEnvelope, WasmlineManifest};

use super::{canonicalize_manifest, encode_manifest_canonical, validate_manifest, ManifestError, CURRENT_FORMAT_VERSION, MAX_MANIFEST_BYTES, MAX_PAYLOAD_BYTES, SIGNATURE_ALGORITHM, SIGNING_DOMAIN};

/// Builds the exact domain-separated Ed25519 signing input.
pub fn signing_message(format_version: i32, public_key_id: Option<&str>, payload: &[u8]) -> Vec<u8> {
    let version = format_version.to_be_bytes();
    if format_version == 1 {
        let mut output = Vec::with_capacity(SIGNING_DOMAIN.len() + 4 + payload.len());
        output.extend_from_slice(SIGNING_DOMAIN);
        output.extend_from_slice(&version);
        output.extend_from_slice(payload);
        return output;
    }
    let key_id = public_key_id.unwrap_or("").as_bytes();
    let mut output = Vec::with_capacity(SIGNING_DOMAIN.len() + 8 + key_id.len() + payload.len());
    output.extend_from_slice(SIGNING_DOMAIN);
    output.extend_from_slice(&version);
    output.extend_from_slice(&(key_id.len() as u32).to_be_bytes());
    output.extend_from_slice(key_id);
    output.extend_from_slice(payload);
    output
}

pub fn parse_private_key(private_key_hex: &str) -> Result<SigningKey, ManifestError> {
    let trimmed = private_key_hex.trim();
    let bytes = hex::decode(trimmed).map_err(|error| ManifestError::Key(error.to_string()))?;
    let seed: [u8; 32] = match bytes.len() {
        32 => bytes.as_slice().try_into().unwrap(),
        64 => bytes[..32].try_into().unwrap(),
        other => {
            return Err(ManifestError::Key(format!(
                "expected 32-byte seed or 64-byte key pair hex, got {other} bytes"
            )))
        }
    };
    Ok(SigningKey::from_bytes(&seed))
}

pub fn sign_manifest(
    manifest: &WasmlineManifest,
    private_key_hex: &str,
    public_key_id: Option<&str>,
) -> Result<Vec<u8>, ManifestError> {
    let manifest = canonicalize_manifest(manifest.clone());
    validate_manifest(&manifest)?;
    let payload = encode_manifest_canonical(&manifest);
    if payload.len() > MAX_PAYLOAD_BYTES {
        return Err(ManifestError::validation(format!(
            "Manifest payload is {} bytes; maximum is {MAX_PAYLOAD_BYTES} bytes.",
            payload.len()
        )));
    }
    let key = parse_private_key(private_key_hex)?;
    let message = signing_message(CURRENT_FORMAT_VERSION, public_key_id, &payload);
    let signature = key.sign(&message);
    let envelope = SignedManifestEnvelope {
        signature: signature.to_bytes().to_vec(),
        algorithm: SIGNATURE_ALGORITHM.into(),
        public_key_id: public_key_id.map(|value| value.to_string()),
        format_version: CURRENT_FORMAT_VERSION,
        payload,
    };
    let encoded = envelope.encode_to_vec();
    if encoded.len() > MAX_MANIFEST_BYTES {
        return Err(ManifestError::validation(format!(
            "Signed manifest is {} bytes; maximum is {MAX_MANIFEST_BYTES} bytes.",
            encoded.len()
        )));
    }
    Ok(encoded)
}

pub fn public_key_hex(private_key_hex: &str) -> Result<String, ManifestError> {
    let key = parse_private_key(private_key_hex)?;
    Ok(hex::encode(key.verifying_key().to_bytes()))
}

pub fn keypair_from_seed(seed: [u8; 32]) -> (String, String) {
    let key = SigningKey::from_bytes(&seed);
    let seed_hex = hex::encode(seed);
    let public_hex = hex::encode(key.verifying_key().to_bytes());
    (seed_hex, public_hex)
}

pub fn validate_public_key_hex(public_key_hex: &str) -> Result<String, ManifestError> {
    let trimmed = public_key_hex.trim();
    let key_bytes = hex::decode(trimmed)
        .map_err(|error| ManifestError::Key(format!("invalid public key hex: {error}")))?;
    let key_array: [u8; 32] = key_bytes
        .as_slice()
        .try_into()
        .map_err(|_| ManifestError::Key("Ed25519 public key must be 32 bytes (64 hex chars)".into()))?;
    VerifyingKey::from_bytes(&key_array)
        .map_err(|error| ManifestError::Key(format!("invalid Ed25519 public key: {error}")))?;
    Ok(hex::encode(key_array))
}

pub fn verify_signature(
    envelope: &SignedManifestEnvelope,
    public_key_hex: &str,
) -> Result<bool, ManifestError> {
    let key_bytes = hex::decode(public_key_hex.trim())
        .map_err(|error| ManifestError::Signature(format!("invalid public key hex: {error}")))?;
    let key_array: [u8; 32] = key_bytes
        .as_slice()
        .try_into()
        .map_err(|_| ManifestError::Signature("Ed25519 public key must be 32 bytes".into()))?;
    let verifying_key = VerifyingKey::from_bytes(&key_array)
        .map_err(|error| ManifestError::Signature(error.to_string()))?;
    let signature_bytes: [u8; 64] = envelope
        .signature
        .as_slice()
        .try_into()
        .map_err(|_| ManifestError::Signature("signature must be 64 bytes".into()))?;
    let signature = Signature::from_bytes(&signature_bytes);
    let message = signing_message(
        envelope.format_version,
        envelope.public_key_id.as_deref(),
        &envelope.payload,
    );
    Ok(verifying_key.verify(&message, &signature).is_ok())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignatureInspection {
    pub status: String,
    pub algorithm: String,
    pub format_version: i32,
    pub public_key_id: Option<String>,
    pub signature_size_bytes: usize,
    pub payload_size_bytes: usize,
    pub envelope_size_bytes: usize,
    pub signer_key_hex: Option<String>,
}

pub fn inspect_signature(
    envelope: &SignedManifestEnvelope,
    trusted_public_keys: &[String],
) -> SignatureInspection {
    let mut status = if trusted_public_keys.is_empty() {
        "unknown_key".to_string()
    } else {
        "invalid".to_string()
    };
    let mut signer = None;
    for key in trusted_public_keys {
        match verify_signature(envelope, key) {
            Ok(true) => {
                status = "valid".to_string();
                signer = Some(key.clone());
                break;
            }
            Ok(false) => {}
            Err(_) => {}
        }
    }
    SignatureInspection {
        status,
        algorithm: envelope.algorithm.clone(),
        format_version: envelope.format_version,
        public_key_id: envelope.public_key_id.clone(),
        signature_size_bytes: envelope.signature.len(),
        payload_size_bytes: envelope.payload.len(),
        envelope_size_bytes: envelope.encode_to_vec().len(),
        signer_key_hex: signer,
    }
}
