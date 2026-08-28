use anyhow::Context;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "retrohub",
    version,
    about = "RetroHub command-line test interface"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Passively inspect a directory; no discovered program is executed.
    Scan {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Initialize or inspect the local SQLite database.
    Database {
        #[arg(long, default_value = "retrohub.db")]
        path: PathBuf,
    },
}
fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();
    let cli = Cli::parse();
    match cli.command {
        Command::Scan { path, json } => {
            let report = retrohub_detector::scan_directory(&path)
                .with_context(|| format!("failed to scan {}", path.display()))?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!(
                    "Source: {}\nFiles: {}\nSize: {} bytes\nExecutables: {}\nInstallers: {}\nWarnings: {}",
                    report.root.display(),
                    report.file_count,
                    report.total_bytes,
                    report.executables.len(),
                    report.installers.len(),
                    report.warnings.len()
                );
            }
        }
        Command::Database { path } => {
            let db = retrohub_database::Database::open(&path)?;
            println!(
                "Database: {}\nSchema: {}\nGames: {}",
                path.display(),
                db.schema_version()?,
                db.game_count()?
            );
        }
    }
    Ok(())
}
