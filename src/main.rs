use std::process::ExitCode;

use clap::Parser;

mod app;
mod cli;
mod tui;
mod ui;

use crate::cli::{Cli, Commands};

fn main() -> ExitCode {
    if let Err(error) = color_eyre::install() {
        eprint!("Failed to install color_eyre: {}", error);
        return ExitCode::from(2);
    }

    let cli = Cli::parse();

    match cli.command {
        None => match run_tui(cli.manifest.as_deref()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("Error: {:?}", e);
                ExitCode::from(2)
            }
        },
        Some(ref cmd) => match run_cli(cmd, &cli) {
            Ok(code) => ExitCode::from(code),
            Err(e) => {
                eprintln!("Error: {:?}", e);
                ExitCode::from(2)
            }
        },
    }
}

fn run_tui(manifest_override: Option<&str>) -> color_eyre::Result<()> {
    let mut app = app::App::new();
    tui::run(&mut app)?;
    Ok(())
}

fn run_cli(cmd: &Commands, cli: &Cli) -> color_eyre::Result<u8> {
    match cmd {
        Commands::Install { profiles } => {
            println!("Install: {}", profiles.join(", "));
            Ok(0)
        }
        Commands::Uninstall { profiles } => {
            println!("Uninstall: {}", profiles.join(", "));
            Ok(0)
        }
        Commands::Status => {
            println!("Status");
            Ok(0)
        }
        Commands::Dotfiles { action } => {
            println!("Dotfiles: {:?}", action);
            Ok(0)
        }
        Commands::Health => {
            println!("Health");
            Ok(0)
        }
    }
}
