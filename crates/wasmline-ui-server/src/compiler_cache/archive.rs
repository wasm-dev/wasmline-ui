use std::path::Path;

use anyhow::{bail, Result};

pub(super) fn extract_archive(archive: &Path, staging: &Path, format: &str) -> Result<()> {
    std::fs::create_dir_all(staging)?;
    match format {
        "TAR_GZ" | "TAR" => {
            let file = std::fs::File::open(archive)?;
            if format == "TAR_GZ" {
                let decoder = flate2::read::GzDecoder::new(file);
                let mut archive = tar::Archive::new(decoder);
                archive.unpack(staging)?;
            } else {
                let mut archive = tar::Archive::new(file);
                archive.unpack(staging)?;
            }
        }
        "ZIP" => {
            let file = std::fs::File::open(archive)?;
            let mut zip = zip::ZipArchive::new(file)?;
            for index in 0..zip.len() {
                let mut entry = zip.by_index(index)?;
                let Some(enclosed) = entry.enclosed_name() else {
                    bail!("zip entry escapes extraction directory");
                };
                let target = staging.join(enclosed);
                if entry.is_dir() {
                    std::fs::create_dir_all(&target)?;
                } else {
                    if let Some(parent) = target.parent() {
                        std::fs::create_dir_all(parent)?;
                    }
                    let mut output = std::fs::File::create(&target)?;
                    std::io::copy(&mut entry, &mut output)?;
                }
            }
        }
        other => bail!("unsupported compiler archive format '{other}'"),
    }
    Ok(())
}
