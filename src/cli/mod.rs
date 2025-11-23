pub mod commands;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "lpm")]
#[command(about = "LPM - User-Local Package Manager for macOS")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(short, long, global = true)]
    pub quiet: bool,

    #[arg(short, long, global = true)]
    pub verbose: bool,

    #[arg(long, global = true)]
    pub json: bool,

    #[arg(short, long, global = true)]
    pub yes: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    Install(commands::InstallArgs),
    Remove(commands::RemoveArgs),
    Reinstall(commands::ReinstallArgs),
    List,
    Search(commands::SearchArgs),
}

