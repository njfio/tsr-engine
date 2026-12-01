//! `tsr-canon` — check a claim against the crossings and stops the TSR books print.
//!
//! Exit codes: 0 agree, 1 contradict, 3 not covered, 2 usage error, 4 bad data. With
//! `--co-created`, a clash counts as contradict and not printed as not covered.

use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use tsr_canon::{canon, Claim, CoCreatedOutcome, Outcome};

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
        /// Also compare this co-created result with the one Book 1 prints for the subject.
        #[arg(long)]
        co_created: Option<String>,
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
        Command::Check {
            subject,
            verdict,
            co_created,
        } => {
            let claim = match verdict {
                ClaimArg::Crosses => Claim::Crosses,
                ClaimArg::Stops => Claim::Stops,
            };
            let outcome = canon.check(&subject, claim);
            print!("{}", outcome.render(&subject, claim));
            let mut code = match outcome {
                Outcome::Agree(_) => 0,
                Outcome::Contradict(_) => 1,
                Outcome::NotCovered { .. } => 3,
            };
            if let Some(result) = co_created {
                let co = canon.check_co_created(&subject, &result);
                print!("{}", co.render(&subject, &result));
                // A clash counts as a contradiction; otherwise not printed counts as not covered.
                code = match (code, co) {
                    (1, _) | (_, CoCreatedOutcome::Clashes(_)) => 1,
                    (3, _) | (_, CoCreatedOutcome::NotPrinted { .. }) => 3,
                    _ => 0,
                };
            }
            ExitCode::from(code)
        }
    }
}
