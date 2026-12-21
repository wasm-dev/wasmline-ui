//! Filesystem layout shared by build execution, HTTP downloads and compiler verification.
//! Database metadata remains in `db`; these helpers never delete a build record.

use std::io::Read;
use std::path::{Component, Path, PathBuf};

use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use wasmline_ui_core::aot::artifact_extension;
use wasmline_ui_proto::ArtifactFormat;

use crate::config::Config;

pub fn sha256_bytes(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub fn sha256_file(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

pub fn is_sha256_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn require_digest(value: &str) -> Result<()> {
    if !is_sha256_digest(value) {
        bail!("invalid content SHA-256");
    }
    Ok(())
}

fn safe_relative_path(value: &str) -> bool {
    !value.is_empty()
        && !value.contains('\\')
        && Path::new(value).components().all(|component| {
            matches!(component, Component::Normal(_) | Component::CurDir)
        })
}

pub fn job_input_path(config: &Config, id: &str) -> Result<PathBuf> {
    if id.is_empty() || id.contains(['/', '\\']) || matches!(id, "." | "..") {
        bail!("invalid build job ID");
    }
    Ok(config.jobs_dir.join(id).join("input.wasm"))
}

pub fn artifact_content_path(config: &Config, sha256: &str, format: ArtifactFormat) -> Result<PathBuf> {
    require_digest(sha256)?;
    Ok(config.artifacts_dir.join("sha256").join(&sha256[..2])
        .join(format!("{sha256}.{}", artifact_extension(format))))
}

pub fn artifact_format_extension(format: &str) -> &'static str {
    match format {
        "RAW_WASM" => "wasm",
        "CWASM" => "cwasm",
        "PWASM" => "pwasm",
        _ => "bin",
    }
}

fn ensure_existing_path_within(path: &Path, root: &Path) -> Result<()> {
    let canonical = path.canonicalize().with_context(|| "resolving content-store path")?;
    let root = root.canonicalize().with_context(|| "resolving content-store root")?;
    if !canonical.starts_with(root) {
        bail!("content-store path escapes its root");
    }
    Ok(())
}

pub fn artifact_path(config: &Config, relative_path: &str, sha256: &str, format: &str) -> Result<PathBuf> {
    require_digest(sha256)?;
    // Preserve the historical leading-slash spelling, but never interpret parent
    // components from stored metadata as a filesystem escape.
    let normalized = relative_path.trim_start_matches('/');
    if safe_relative_path(normalized) {
        let candidate = config.data_dir.join(normalized);
        if candidate.is_file() {
            ensure_existing_path_within(&candidate, &config.artifacts_dir)?;
            return Ok(candidate);
        }
    }
    let fallback = config.artifacts_dir.join("sha256").join(&sha256[..2])
        .join(format!("{sha256}.{}", artifact_format_extension(format)));
    if fallback.exists() {
        ensure_existing_path_within(&fallback, &config.artifacts_dir)?;
    }
    Ok(fallback)
}

pub fn package_path(config: &Config, sha256: &str) -> Result<PathBuf> {
    require_digest(sha256)?;
    let path = config.packages_dir.join(format!("{sha256}.wlm"));
    if path.exists() {
        ensure_existing_path_within(&path, &config.packages_dir)?;
    }
    Ok(path)
}

/// Publishes complete content using the same sibling-temp-file strategy as AOT outputs.
pub fn write_content(destination: &Path, bytes: &[u8], overwrite: bool) -> Result<()> {
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if overwrite || !destination.exists() {
        let temp = destination.with_extension(format!("{}.tmp", uuid::Uuid::new_v4().simple()));
        let result = (|| {
            std::fs::write(&temp, bytes)?;
            std::fs::rename(&temp, destination)?;
            Ok::<_, std::io::Error>(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        result?;
    }
    Ok(())
}

pub fn directory_size(path: &Path) -> u64 {
    fn walk(path: &Path, total: &mut u64) {
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                let entry_path = entry.path();
                if entry_path.is_dir() {
                    walk(&entry_path, total);
                } else if let Ok(meta) = entry.metadata() {
                    *total += meta.len();
                }
            }
        }
    }
    let mut total = 0;
    walk(path, &mut total);
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{CommonArgs, ServeArgs};
    use wasmline_ui_core::aot::artifact_relative_path;

    fn config() -> Config {
        Config::from_serve(ServeArgs {
            host: Some("127.0.0.1".into()), port: Some(8787), open: false,
            common: CommonArgs {
                wasmline_home: Some(PathBuf::from("/unused/wasmline-storage-tests")),
                ..CommonArgs::default()
            },
        })
    }

    #[test]
    fn digest_and_relative_paths_reject_traversal() {
        assert!(is_sha256_digest(&"a".repeat(64)));
        for value in ["../manifest", "short", &"A".repeat(64), &"g".repeat(64)] {
            assert!(!is_sha256_digest(value));
        }
        for value in ["../outside", "artifacts/../../outside", "/absolute", "C:\\outside"] {
            assert!(!safe_relative_path(value));
        }
        assert!(safe_relative_path("artifacts/sha256/ab/digest.cwasm"));
        assert!(job_input_path(&config(), "../job").is_err());
        assert!(package_path(&config(), "../manifest").is_err());
    }

    #[test]
    fn content_layout_and_legacy_fallback_are_unchanged() {
        let config = config();
        let digest = "ab".repeat(32);
        let relative = artifact_relative_path(&digest, ArtifactFormat::Cwasm);
        assert_eq!(relative, format!("artifacts/sha256/ab/{digest}.cwasm"));
        let path = artifact_content_path(&config, &digest, ArtifactFormat::Cwasm).unwrap();
        assert_eq!(artifact_path(&config, "/missing/legacy/path", &digest, "CWASM").unwrap(), path);
        assert_eq!(package_path(&config, &digest).unwrap(), config.packages_dir.join(format!("{digest}.wlm")));
    }

    #[test]
    fn digest_matches_known_bytes() {
        assert_eq!(sha256_bytes(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    struct TestStore { root: PathBuf, config: Config }

    impl TestStore {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!("wasmline-ui-storage-test-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir(&root).unwrap();
            let config = Config::from_serve(ServeArgs {
                host: Some("127.0.0.1".into()), port: Some(8787), open: false,
                common: CommonArgs { wasmline_home: Some(root.clone()), ..CommonArgs::default() },
            });
            config.ensure_dirs().unwrap();
            Self { root, config }
        }
    }

    impl Drop for TestStore {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.root); }
    }

    #[test]
    fn content_publication_preserves_artifact_reuse_and_package_overwrite() {
        let store = TestStore::new();
        let destination = store.config.packages_dir.join("fixture.wlm");
        write_content(&destination, b"first", false).unwrap();
        write_content(&destination, b"second", false).unwrap();
        assert_eq!(std::fs::read(&destination).unwrap(), b"first");
        write_content(&destination, b"complete replacement", true).unwrap();
        assert_eq!(std::fs::read(&destination).unwrap(), b"complete replacement");
        assert_eq!(sha256_file(&destination).unwrap(), sha256_bytes(b"complete replacement"));
        assert_eq!(std::fs::read_dir(&store.config.packages_dir).unwrap().count(), 1);
    }

    #[test]
    fn stored_leading_slash_and_content_addressed_fallback_remain_readable() {
        let store = TestStore::new();
        let digest = sha256_bytes(b"artifact");
        let destination = artifact_content_path(&store.config, &digest, ArtifactFormat::Cwasm).unwrap();
        write_content(&destination, b"artifact", false).unwrap();
        let relative = artifact_relative_path(&digest, ArtifactFormat::Cwasm);
        assert_eq!(artifact_path(&store.config, &format!("/{relative}"), &digest, "CWASM").unwrap(), destination);
        assert_eq!(artifact_path(&store.config, "../../outside", &digest, "CWASM").unwrap(), destination);
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_artifact_and_package_cannot_escape_their_store() {
        let store = TestStore::new();
        let outside = store.root.join("outside");
        std::fs::write(&outside, b"outside content").unwrap();
        let digest = "a".repeat(64);
        let artifact = store.config.artifacts_dir.join("legacy.cwasm");
        std::os::unix::fs::symlink(&outside, &artifact).unwrap();
        assert!(artifact_path(&store.config, "artifacts/legacy.cwasm", &digest, "CWASM").is_err());
        let package = store.config.packages_dir.join(format!("{digest}.wlm"));
        std::os::unix::fs::symlink(&outside, &package).unwrap();
        assert!(package_path(&store.config, &digest).is_err());
    }
}
