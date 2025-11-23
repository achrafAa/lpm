mod cli;
mod config;
mod database;
mod download;
mod package;
mod recipe;
mod tui;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use config::ensure_lpm_dirs;

#[tokio::main]
async fn main() -> Result<()> {
    ensure_lpm_dirs()?;

    let cli = Cli::parse();

    match cli.command {
        Commands::Install(args) => {
            package::install_package(&args.package, false, cli.quiet).await?;
        }
        Commands::Remove(args) => {
            package::remove_package(&args.package).await?;
        }
        Commands::Reinstall(args) => {
            package::install_package(&args.package, true, cli.quiet).await?;
        }
        Commands::List => {
            let db = database::Database::new()?;
            let packages = db.list_packages()?;
            if packages.is_empty() {
                println!("No packages installed.");
            } else {
                println!("Installed packages:");
                for (name, version, path) in packages {
                    println!("  {} {} ({})", name, version, path);
                }
            }
        }
        Commands::Search(args) => {
            let recipes = recipe::list_recipes()?;
            let matches: Vec<_> = recipes
                .iter()
                .filter(|r| r.contains(&args.query))
                .collect();
            if matches.is_empty() {
                println!("No recipes found matching '{}'", args.query);
            } else {
                println!("Found {} recipes:", matches.len());
                for recipe in matches {
                    println!("  {}", recipe);
                }
            }
        }
    }

    Ok(())
}
