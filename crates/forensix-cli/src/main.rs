use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::PathBuf,
};

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use forensix_core::{analyze_with_rea, MAX_REA_INPUT_BYTES};

#[derive(Parser)]
#[command(
    name = "forensix",
    version,
    about = "Offline-first digital forensic analyser"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print build and engine information.
    Info,
    /// Perform deterministic local triage on one evidence file.
    Analyze {
        /// Path to the evidence file. The source is opened read-only.
        evidence: PathBuf,
        /// Evidence platform label recorded in provenance.
        #[arg(long, default_value = "unknown")]
        platform: String,
        /// Create a new JSON report at this path (existing files are never overwritten).
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Commands::Info => {
            println!(
                "ForensiX {} — foundational engine",
                env!("CARGO_PKG_VERSION")
            );
            println!("Evidence analysis: local/offline by default");
            println!("REA engine: pinned deterministic analysis library");
            println!("Status: early development; see repository capability notes");
            Ok(())
        }
        Commands::Analyze {
            evidence,
            platform,
            output,
        } => analyze_file(evidence, platform, output),
    }
}

fn analyze_file(evidence: PathBuf, platform: String, output: Option<PathBuf>) -> Result<()> {
    let file = File::open(&evidence)
        .with_context(|| format!("cannot open evidence read-only: {}", evidence.display()))?;
    let size = file.metadata()?.len();
    if size > MAX_REA_INPUT_BYTES as u64 {
        bail!(
            "evidence is {size} bytes; current in-memory analysis limit is {MAX_REA_INPUT_BYTES} bytes"
        );
    }

    let capacity = usize::try_from(size).context("evidence size is not addressable")?;
    let mut bytes = Vec::with_capacity(capacity);
    file.take(MAX_REA_INPUT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .context("failed while reading evidence")?;
    if bytes.len() > MAX_REA_INPUT_BYTES {
        bail!("evidence exceeded the analysis limit while being read");
    }

    let records = analyze_with_rea(platform, evidence.display().to_string(), &bytes)?;
    let report = serde_json::to_vec_pretty(&records)?;

    match output {
        Some(path) => {
            let mut destination = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .with_context(|| {
                    format!(
                        "cannot create report (existing files are not overwritten): {}",
                        path.display()
                    )
                })?;
            destination.write_all(&report)?;
            destination.write_all(b"\n")?;
            println!(
                "Wrote {} forensic records to {}",
                records.len(),
                path.display()
            );
        }
        None => {
            let stdout = std::io::stdout();
            let mut handle = stdout.lock();
            handle.write_all(&report)?;
            handle.write_all(b"\n")?;
        }
    }
    Ok(())
}
