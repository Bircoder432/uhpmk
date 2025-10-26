use crate::error::PackerError;
use semver::Version;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Represents the source of a package.
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type", content = "value")]
pub enum Source {
    Url(String),
    LocalPath(String),
    Raw(String),
}

impl Source {
    pub fn as_str(&self) -> &str {
        match self {
            Source::Url(s) | Source::Raw(s) => s,
            Source::LocalPath(p) => p,
        }
    }
}

/// Represents a dependency with name and version
#[derive(Serialize, Deserialize, Debug)]
pub struct Dependency {
    pub name: String,
    #[serde(with = "version_serde")]
    pub version: Version,
}

/// Represents a UHPM package with its metadata and dependencies.
#[derive(Serialize, Deserialize, Debug)]
pub struct Package {
    name: String,
    author: String,
    #[serde(with = "version_serde")]
    version: Version,
    src: Source,
    checksum: String,
    #[serde(default)]
    dependencies: Vec<Dependency>,
}

// Кастомная сериализация/десериализация для Version
mod version_serde {
    use semver::Version;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(version: &Version, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&version.to_string())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Version, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Version::parse(&s).map_err(serde::de::Error::custom)
    }
}

impl Package {
    pub fn new(
        name: impl Into<String>,
        version: Version,
        author: impl Into<String>,
        src: Source,
        checksum: impl Into<String>,
        dependencies: Vec<(String, Version)>,
    ) -> Self {
        let deps = dependencies
            .into_iter()
            .map(|(name, version)| Dependency { name, version })
            .collect();

        Self {
            name: name.into(),
            version,
            author: author.into(),
            src,
            checksum: checksum.into(),
            dependencies: deps,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn author(&self) -> &str {
        &self.author
    }

    pub fn version(&self) -> &Version {
        &self.version
    }

    pub fn src(&self) -> &Source {
        &self.src
    }

    pub fn checksum(&self) -> &str {
        &self.checksum
    }

    pub fn dependencies(&self) -> Vec<(String, Version)> {
        self.dependencies
            .iter()
            .map(|dep| (dep.name.clone(), dep.version.clone()))
            .collect()
    }

    pub fn from_toml_file<P: AsRef<Path>>(path: P) -> Result<Self, PackerError> {
        let data = fs::read_to_string(path)?;
        let pkg: Package = toml::from_str(&data)?;
        Ok(pkg)
    }

    pub fn template() -> Self {
        Package {
            name: "my_package".to_string(),
            author: "YourName".to_string(),
            version: Version::parse("0.1.0").unwrap(),
            src: Source::Raw("TODO".to_string()),
            checksum: "TODO".to_string(),
            dependencies: vec![],
        }
    }

    pub fn save_to_toml(&self, path: &Path) -> Result<(), PackerError> {
        let toml_str = toml::to_string_pretty(self)?;
        fs::write(path, toml_str)?;
        Ok(())
    }
}

/// Parses package metadata from TOML file
pub fn meta_parser(meta_path: &Path) -> Result<Package, PackerError> {
    let data = fs::read_to_string(meta_path)?;
    let pkg: Package = toml::from_str(&data).map_err(PackerError::TomlParse)?;
    Ok(pkg)
}

/// Saves a symlist template (`symlist`)
pub fn save_symlist_template(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let symlist_template = r#"# Symlink list for package
# Format: <source_path> <target_path_with_variables>
#
# Available variables:
#   $HOME - user home directory
#   $XDG_DATA_HOME - user data directory (~/.local/share)
#   $XDG_CONFIG_HOME - user config directory (~/.config)
#   $XDG_BIN_HOME - user bin directory (~/.local/bin)

bin/my_binary $HOME/.local/bin/my_binary
share/applications/my_app.desktop $XDG_DATA_HOME/applications/my_app.desktop
"#;
    fs::write(path, symlist_template)?;
    Ok(())
}

/// Saves a uhpbuild script template
pub fn save_uhpbuild_template(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let uhpbuild_template = r#"#!/bin/bash
# UHPM Build Script
# This script will be executed when building the package with 'uhpmk build'
# The built package should be placed in the 'package' directory

set -e  # Exit on any error

echo "=== UHPM Package Build ==="
echo "Package: $(basename "$(pwd)")"
echo "Build started at: $(date)"

# Create package directory structure
mkdir -p package/bin
mkdir -p package/share/applications
mkdir -p package/lib
mkdir -p package/include

# Example: Build a simple C program
# Uncomment and modify the following lines for your project:

# echo "Building the project..."
# gcc -o package/bin/my_program src/main.c

# echo "Creating desktop entry..."
# cat > package/share/applications/my_program.desktop << EOF
# [Desktop Entry]
# Version=1.0
# Type=Application
# Name=My Program
# Comment=A sample application
# Exec=my_program
# Icon=my_program
# Terminal=false
# Categories=Utility;
# EOF

# Copy metadata files
if [ -f "uhp.toml" ]; then
    cp uhp.toml package/
fi

if [ -f "symlist" ]; then
    cp symlist package/
fi

echo "Build completed at: $(date)"
echo "Package contents:"
find package -type f -print

echo "=== Build Finished ==="
"#;

    fs::write(path, uhpbuild_template)?;

    // Set executable permissions on Unix-like systems
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(path)?.permissions();
        perms.set_mode(0o755); // rwxr-xr-x
        fs::set_permissions(path, perms)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_serialization() {
        let version = Version::parse("1.2.3").unwrap();
        let package = Package::new(
            "test",
            version,
            "author",
            Source::Raw("content".to_string()),
            "checksum",
            vec![],
        );

        let toml_str = toml::to_string_pretty(&package).unwrap();
        assert!(toml_str.contains("version = \"1.2.3\""));
    }

    #[test]
    fn test_version_deserialization() {
        let toml_content = r#"
            name = "test_package"
            author = "Test Author"
            version = "2.0.1"
            checksum = "abc123"

            [src]
            type = "Raw"
            value = "test content"
        "#;

        let package: Package = toml::from_str(toml_content).unwrap();
        assert_eq!(package.version(), &Version::parse("2.0.1").unwrap());
    }

    #[test]
    fn test_uhpbuild_template_creation() {
        let temp_dir = tempfile::tempdir().unwrap();
        let uhpbuild_path = temp_dir.path().join("uhpbuild");

        save_uhpbuild_template(&uhpbuild_path).unwrap();

        assert!(uhpbuild_path.exists());
        let content = fs::read_to_string(&uhpbuild_path).unwrap();
        assert!(content.contains("UHPM Build Script"));
        assert!(content.contains("#!/bin/bash"));
    }
}
