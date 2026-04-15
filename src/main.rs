//! veri-kalem CLI entry point.
//!
//! @problem Researchers writing software need a single, low-friction
//! command that turns an annotated codebase into publication-ready
//! artifacts. Existing tools (rustdoc, mkdocs, sphinx) target API
//! reference, not scientific argument.
//!
//! @contribution A `clap`-driven CLI with three verbs — `extract`,
//! `lint`, `render` — that operate on the same Corpus type, so that
//! every paper target shares one provenance representation.
//!
//! @cite{smith2018joss}

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

use veri_kalem::pipeline::runner;

#[derive(Parser, Debug)]
#[command(
    name = "veri-kalem",
    version,
    about = "Extracts scientific publications from annotated codebases",
    long_about = None
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Extract annotations from source, ADRs, commits, and hypotheses
    /// into a single Corpus YAML file.
    Extract {
        #[arg(long)]
        source: Option<PathBuf>,
        #[arg(long)]
        adrs: Option<PathBuf>,
        #[arg(long)]
        commits: Option<PathBuf>,
        #[arg(long)]
        hypotheses: Option<PathBuf>,
        #[arg(long)]
        refs: Option<PathBuf>,
        #[arg(long)]
        output: PathBuf,
    },
    /// Lint annotations: every public module must carry @problem and
    /// one of (@contribution | @research). See ADR-005.
    Lint {
        #[arg(long)]
        strict: bool,
        #[arg(long)]
        source: PathBuf,
        #[arg(long)]
        adrs: Option<PathBuf>,
    },
    /// Render a Quarto template against an extracted corpus.
    Render {
        #[arg(long)]
        corpus: PathBuf,
        #[arg(long)]
        target: String,
        #[arg(long)]
        output: PathBuf,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Extract {
            source,
            adrs,
            commits,
            hypotheses,
            refs,
            output,
        } => {
            runner::run_extract(runner::ExtractInputs {
                source,
                adrs,
                commits,
                hypotheses,
                refs,
                output,
            })
            .await
        }
        Command::Lint {
            strict,
            source,
            adrs,
        } => runner::run_lint(strict, source, adrs).await,
        Command::Render {
            corpus,
            target,
            output,
        } => runner::run_render(corpus, target, output).await,
    }
}
