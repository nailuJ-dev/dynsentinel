use std::{fs, path::PathBuf};

use anyhow::Context;
use clap::Parser;
use dynsentinel_core::{demo_request, analyze_request, AnalysisRequest};

const MAX_INPUT_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Debug, Parser)]
#[command(
    name = "dynsentinel",
    version,
    about = "Physics-inspired embedded anomaly detection for multivariate dynamical systems"
)]
struct Cli {
    #[arg(long)]
    input: Option<PathBuf>,
    #[arg(long)]
    compact: bool,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let request = match cli.input {
        Some(path) => read_request(&path)?,
        None => demo_request(),
    };
    let response = analyze_request(&request).context("domain evaluation failed")?;
    if cli.compact {
        println!("{}", serde_json::to_string(&response)?);
    } else {
        println!("{}", serde_json::to_string_pretty(&response)?);
    }
    Ok(())
}

fn read_request(path: &PathBuf) -> anyhow::Result<AnalysisRequest> {
    let metadata =
        fs::metadata(path).with_context(|| format!("failed to inspect {}", path.display()))?;
    anyhow::ensure!(metadata.is_file(), "input must be a regular file");
    anyhow::ensure!(
        metadata.len() <= MAX_INPUT_BYTES,
        "input exceeds {MAX_INPUT_BYTES} bytes"
    );
    let contents =
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;
    serde_json::from_str(&contents)
        .with_context(|| format!("failed to parse {}", path.display()))
}
