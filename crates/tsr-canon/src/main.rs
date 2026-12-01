//! `tsr-canon` — check a claim against the crossings and stops the TSR books print.
//!
//! Exit codes: 0 agree, 1 contradict, 3 not covered, 2 usage error, 4 bad data.

use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use tsr_canon::{canon, Claim, Outcome};

#[derive(Parser)]
#[command(
    name = "tsr-canon",
    about = "Check a claim against the crossings and stops the TSR books print"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Load and validate the canon data.
    Validate,
    /// Check "SUBJECT crosses" or "SUBJECT stops" against the printed rows.
    Check {
        /// The relationship, exactly as printed (e.g. "c → C" or "Δt = γ τ₀").
        subject: String,
        verdict: ClaimArg,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum ClaimArg {
    Crosses,
    Stops,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let canon = match canon() {
        Ok(canon) => canon,
        Err(e) => {
            eprintln!("tsr-canon: {e}");
            return ExitCode::from(4);
        }
    };
    match cli.command {
        Command::Validate => {
            println!("{} rows load and validate", canon.rows.len());
            ExitCode::SUCCESS
        }
        Command::Check { subject, verdict } => {
            let claim = match verdict {
                ClaimArg::Crosses => Claim::Crosses,
                ClaimArg::Stops => Claim::Stops,
            };
            let outcome = canon.check(&subject, claim);
            print!("{}", outcome.render(&subject, claim));
            ExitCode::from(match outcome {
                Outcome::Agree(_) => 0,
                Outcome::Contradict(_) => 1,
                Outcome::NotCovered { .. } => 3,
            })
        }
    }
}
