use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "nura")]
pub struct Cli {
    /// Path to the packages.toml manifest
    #[arg(short, long)]
    pub manifest: Option<String>,

    /// Skip confirmation prompts
    #[arg(short, long)]
    pub yes: bool,

    /// Show what would be done without executing
    #[arg(long)]
    pub dry_run: bool,

    /// Increase output verbosity
    #[arg(short, long)]
    pub verbose: bool,

    /// Suppress non-error output
    #[arg(short, long)]
    pub quiet: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Install packages for the given profiles
    Install {
        /// Profile names to install (e.g. kde hyprland)
        profiles: Vec<String>,
    },

    /// Deactivate profiles and remove orphaned packages
    Uninstall {
        /// Profile names to install (e.g. kde hyprland)
        profiles: Vec<String>,
    },

    /// Show package and chezmoi status
    Status,

    /// Manage dotfiles via chezmoi
    Dotfiles {
        #[command(subcommand)]
        action: DotfilesAction,
    },

    // Run healthcheck
    Health,
}

#[derive(Subcommand, Clone, Copy, Debug)]
pub enum DotfilesAction {
    /// Show chezmoi status
    Status,

    /// Show chezmoi diff
    Diff,

    /// Apply source state to destination
    Apply,

    /// Pull latest changes and apply
    Update,
}
