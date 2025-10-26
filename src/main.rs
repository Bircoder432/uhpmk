//! # UHPM Package Maker (uhpmk)
//!
//! This binary crate provides a command-line utility for creating and packaging UHPM packages.

mod cli;
mod error;
mod package;
mod packer;

use clap::Parser;
use packer::packer;

use crate::cli::{Cli, Commands};
use crate::package::metadata::{Package, save_symlist_template, save_uhpbuild_template};

use std::fs;
use std::process::Command;
use tracing::{error, info};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { out_dir } => {
            let out_dir = out_dir.unwrap_or(std::env::current_dir()?);

            // Create package template
            let pkg = Package::template();
            let out_path = out_dir.join("uhp.toml");
            pkg.save_to_toml(&out_path)?;
            info!("uhpmk.init.uhp_toml_created: {}", out_path.display());

            // Create symlist template
            let symlist_path = out_dir.join("symlist");
            save_symlist_template(&symlist_path)?;
            info!("uhpmk.init.symlist_created: {}", symlist_path.display());

            // Create uhpbuild script template
            let uhpbuild_path = out_dir.join("uhpbuild");
            save_uhpbuild_template(&uhpbuild_path)?;
            info!("uhpmk.init.uhpbuild_created: {}", uhpbuild_path.display());

            info!("uhpmk.init.all_templates_created");
        }

        Commands::Build {
            package_dir,
            pack,
            install: _,
            out_dir,
        } => {
            if !package_dir.exists() {
                error!("uhpmk.build.dir_not_found: {}", package_dir.display());
                return Err("Package directory not found".into());
            }

            let build_script_path = package_dir.join("uhpbuild");
            if !build_script_path.exists() {
                error!(
                    "uhpmk.build.script_not_found: {}",
                    build_script_path.display()
                );
                return Err("Build script not found".into());
            }

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = fs::metadata(&build_script_path)?.permissions();
                perms.set_mode(0o755);
                fs::set_permissions(&build_script_path, perms)?;
            }

            info!(
                "uhpmk.build.executing_script: {}",
                build_script_path.display()
            );

            let status = Command::new(&build_script_path)
                .current_dir(&package_dir)
                .status()?;

            if !status.success() {
                error!("uhpmk.build.script_failed: {}", status.code().unwrap_or(-1));
                return Err("Build script execution failed".into());
            }

            info!("uhpmk.build.script_completed");

            if pack {
                let out_dir = out_dir.unwrap_or(std::env::current_dir()?);
                packer(package_dir.join("package"), out_dir)?;
            }
        }

        Commands::Pack {
            package_dir,
            out_dir,
        } => {
            let out_dir = out_dir.unwrap_or(std::env::current_dir()?);
            packer(package_dir, out_dir)?;
        }
    }

    Ok(())
}
