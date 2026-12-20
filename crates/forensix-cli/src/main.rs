use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "forensix", version, about = "Offline-first digital forensic analyser")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print build and engine information.
    Info,
}

fn main() {
    match Cli::parse().command {
        Commands::Info => {
            println!("ForensiX {} — foundational engine", env!("CARGO_PKG_VERSION"));
            println!("Evidence analysis: local/offline by default");
            println!("Status: early development; see repository capability notes");
        }
    }
}
