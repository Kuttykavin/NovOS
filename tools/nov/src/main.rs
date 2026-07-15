use clap::{Parser, Subcommand};
use std::process::{Command, exit};
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Sha256, Digest};
use chrono::Local;

mod commands;
mod utils;
mod manifest;

#[derive(Parser)]
#[command(name = "nov", about = "NovOS Developer CLI", version = "1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Check system dependencies
    Doctor,
    /// Build the kernel ELF
    Build {
        #[arg(long, default_value_t = true)]
        release: bool,
    },
    /// Generate the bootable ISO
    Iso {
        #[arg(long, default_value_t = true)]
        release: bool,
    },
    /// Launch the VM in VirtualBox
    Run,
    /// Clean build artifacts
    Clean,
    /// Verify ISO, ELF, or a .novpkg signature
    Verify {
        pkg_path: Option<String>,
    },
    /// Display recent logs
    Logs,
    /// Show developer environment status
    Status,
    /// Show project information
    Info,
    /// Validate an application manifest
    Validate {
        #[arg(long)]
        all: bool,
        app_id: Option<String>,
    },
    /// Package an application into a .novpkg
    Pack {
        app_dir: String,
    },
    /// Install a .novpkg to the VirtualBox VM over serial
    Install {
        pkg_path: String,
    },
    /// Uninstall an application from the VM
    Uninstall {
        app_id: String,
    },
    /// List installed applications in the VM
    List,
}

fn main() {
    env_logger::init_from_env(env_logger::Env::default().default_filter_or("info"));
    let cli = Cli::parse();

    let os_root = match utils::find_os_root() {
        Ok(path) => path,
        Err(e) => {
            eprintln!("Error: {}", e);
            exit(1);
        }
    };
    
    // Create logs dir if not exists
    let logs_dir = os_root.join("logs");
    if !logs_dir.exists() {
        fs::create_dir_all(&logs_dir).unwrap_or_default();
    }

    match cli.command {
        Commands::Doctor => commands::doctor::run(&os_root),
        Commands::Build { release } => commands::build::run(&os_root, release),
        Commands::Iso { release } => commands::iso::run(&os_root, release),
        Commands::Run => commands::run::run(&os_root),
        Commands::Clean => commands::clean::run(&os_root),
        Commands::Verify { pkg_path } => commands::verify::run(&os_root, pkg_path.as_deref()),
        Commands::Logs => commands::logs::run(&os_root),
        Commands::Status => commands::status::run(&os_root),
        Commands::Info => commands::info::run(&os_root),
        Commands::Validate { all, app_id } => {
            if all {
                commands::validate::run_all(&os_root);
            } else if let Some(id) = app_id {
                commands::validate::run(&os_root, &id);
            } else {
                eprintln!("Error: specify an app_id or use --all");
                exit(1);
            }
        }
        Commands::Pack { app_dir } => commands::pack::run(&os_root, &app_dir),
        Commands::Install { pkg_path } => commands::install::run(&os_root, &pkg_path),
        Commands::Uninstall { app_id } => commands::uninstall::run(&os_root, &app_id),
        Commands::List => commands::list::run(&os_root),
    }
}
