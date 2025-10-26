use crate::error::PackerError;
use crate::package::metadata::{Package, meta_parser};
use crate::{error, info};
use flate2::Compression;
use flate2::write::GzEncoder;
use std::fs::File;
use std::path::PathBuf;
use tar::Builder;

/// Creates .uhp package archive
pub fn packer(package_dir: PathBuf, out_dir: PathBuf) -> Result<PathBuf, PackerError> {
    let meta_path = package_dir.join("uhp.toml");
    if !meta_path.exists() {
        error!("uhpmk.pack.meta_not_found: {}", meta_path.display());
        return Err(PackerError::Package(format!(
            "uhp.toml not found in {}",
            package_dir.display()
        )));
    }

    let pkg: Package = meta_parser(&meta_path)
        .map_err(|e| PackerError::Package(format!("Failed to parse package metadata: {}", e)))?;

    let filename = format!("{}-{}.uhp", pkg.name(), pkg.version());
    let archive_path = out_dir.join(&filename);

    let tar_gz = File::create(&archive_path)?;
    let enc = GzEncoder::new(tar_gz, Compression::default());
    let mut tar = Builder::new(enc);

    tar.append_dir_all(".", &package_dir)?;
    tar.finish()?;

    info!("uhpmk.pack.package_packed: {}", archive_path.display());
    Ok(archive_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_packer_with_valid_package() {
        let temp_dir = tempdir().unwrap();
        let package_dir = temp_dir.path().to_path_buf();

        // Create a minimal package structure
        std::fs::create_dir_all(&package_dir).unwrap();

        let toml_content = r#"
            name = "test_package"
            author = "Test Author"
            version = "1.0.0"
            checksum = "abc123"

            [src]
            type = "Raw"
            value = "test content"
        "#;

        std::fs::write(package_dir.join("uhp.toml"), toml_content).unwrap();

        let out_dir = tempdir().unwrap();
        let result = packer(package_dir, out_dir.path().to_path_buf());

        assert!(result.is_ok());
        let archive_path = result.unwrap();
        assert!(archive_path.exists());
        assert_eq!(archive_path.extension().unwrap(), "uhp");
    }
}
