use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "mesher")]
#[command(about = "Generate MeshQL configs from database schema", version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Start the guided questionnaire to generate a MeshQL config
    Survey {
        /// Database connection string to introspect
        #[arg(long)]
        dsn: Option<String>,

        /// DDL file or directory to scan
        #[arg(long)]
        ddl: Option<PathBuf>,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Some(Command::Survey { dsn, ddl }) => {
            println!("Mesher survey (stub). dsn={:?}, ddl={:?}", dsn, ddl);
            println!("Next: prompt for modeling choices and emit MeshQL config.");
        }
        None => {
            println!("Mesher CLI stub. Run `mesher survey --help` to get started.");
        }
    }
}
