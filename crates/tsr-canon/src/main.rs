//! `tsr-canon` — check a claim against the crossings and stops the TSR books print.
//!
//! Exit codes: 0 agree, 1 contradict, 3 not covered, 2 usage error, 4 bad data. With
//! `--co-created`, a clash counts as contradict and not printed as not covered. `chain` prints the
//! chain check report and exits 0 (4 on bad data); a fork is reported, never an error.

use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use tsr_canon::chain::{report, ChainData};
use tsr_canon::chain12;
use tsr_canon::chain13;
use tsr_canon::chain14;
use tsr_canon::functor;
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
    /// The mirror as a functor: composition, identities, signs and the centre (docs/mirror-functor.md).
    Chain {
        /// A round 13 or round 14 answer file (id to keeps, turns or none); repeatable, labelled by
        /// file name. A file whose ids all start `c14-` is a round 14 file.
        #[arg(long = "answers", value_name = "PATH")]
        answers: Vec<std::path::PathBuf>,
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
        Command::Chain { answers } => {
            let data = match ChainData::embedded(&canon) {
                Ok(data) => data,
                Err(e) => {
                    eprintln!("tsr-canon: {e}");
                    return ExitCode::from(4);
                }
            };
            let (kinds, centre) = match functor::embedded() {
                Ok(both) => both,
                Err(e) => {
                    eprintln!("tsr-canon: functor data does not parse: {e}");
                    return ExitCode::from(4);
                }
            };
            print!("{}", report(&data, &canon));
            print!("{}", functor::report(&data, &canon, &kinds, &centre));
            let round12 = match chain12::Data12::embedded(&data) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("tsr-canon: {e}");
                    return ExitCode::from(4);
                }
            };
            let key = match chain12::load_key(std::path::Path::new(chain12::KEY_PATH), &round12) {
                Ok(k) => k,
                Err(e) => {
                    eprintln!("tsr-canon: {e}");
                    return ExitCode::from(4);
                }
            };
            print!(
                "{}",
                chain12::report(&round12, &data, &kinds, &canon, key.as_ref())
            );
            let round13 = match chain13::Data13::embedded(&data) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("tsr-canon: {e}");
                    return ExitCode::from(4);
                }
            };
            let round14 = match chain14::Data14::embedded() {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("tsr-canon: {e}");
                    return ExitCode::from(4);
                }
            };
            let mut files = Vec::new();
            let mut files14 = Vec::new();
            for path in &answers {
                let label = path.file_name().map_or_else(
                    || path.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                );
                match chain14::round14_answers(path, &round14) {
                    Ok(Some(f)) => {
                        files14.push((label, f));
                        continue;
                    }
                    Ok(None) => {}
                    Err(e) => {
                        eprintln!("tsr-canon: {}: {e}", path.display());
                        return ExitCode::from(4);
                    }
                }
                match chain13::load_answers(path, &round13) {
                    Ok(f) => files.push((label, f)),
                    Err(e) => {
                        eprintln!("tsr-canon: {}: {e}", path.display());
                        return ExitCode::from(4);
                    }
                }
            }
            print!("{}", chain13::report(&round13, &data, &kinds, &files));
            print!("{}", chain14::report(&round14, &centre, &files14));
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
