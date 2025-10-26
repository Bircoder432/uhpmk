use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// CLI interface for UHPM Package Maker
#[derive(Parser)]
#[command(
    name = "uhpmk",
    version = "1.0",
    about = "Universal Home Package Maker"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

/// Available subcommands for uhpmk
#[derive(Subcommand)]
pub enum Commands {
    /// Initialize a new package template
    Init {
        #[arg(short, long)]
        out_dir: Option<PathBuf>,
    },

    /// Build a package using its build script
    Build {
        #[arg(value_name = "PATH")]
        package_dir: PathBuf,
        #[arg(short, long)]
        pack: bool,
        #[arg(short, long)]
        install: bool,
        #[arg(short, long)]
        out_dir: Option<PathBuf>,
    },

    /// Package a directory into a .uhp archive
    Pack {
        #[arg(value_name = "PATH")]
        package_dir: PathBuf,
        #[arg(short, long)]
        out_dir: Option<PathBuf>,
    },
}
