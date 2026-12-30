//! The demo binary: build the audit tree, then check it in process.
//!
//! The demo exits zero only when the in-process `manifest-audit-verifier`
//! check is clean. With `--tamper` it flips one byte of one artifact after
//! writing the tree and shows that the same check fails, naming the tree
//! node and the artifact that moved.
//!
//! ```text
//! weight-audit-demo --out kit-demo
//! weight-audit-demo --out kit-demo --tamper
//! weight-audit-demo --out kit-demo --verify-only
//! ```

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use weight_audit_kit::manifest::TREE_ROOT;
use weight_audit_kit::pipeline::{run_pipeline, PipelineOptions};
use weight_audit_kit::verify::verify_demo_tree;
use weight_audit_kit::{write_demo_tree, PipelineError};

/// The artifact the demo tampers with.
const TAMPER_TARGET: &str = "merge-report.json";

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(err) => {
            eprintln!("weight-audit-demo: {err}");
            ExitCode::from(1)
        }
    }
}

/// The parsed command line.
struct Args {
    out: PathBuf,
    tamper: bool,
    verify_only: bool,
}

/// Parse the command line.
fn parse_args() -> Result<Args, String> {
    let mut out = PathBuf::from("kit-demo");
    let mut tamper = false;
    let mut verify_only = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => {
                let value = args
                    .next()
                    .ok_or_else(|| "--out needs a directory".to_string())?;
                out = PathBuf::from(value);
            }
            "--tamper" => tamper = true,
            "--verify-only" => verify_only = true,
            "--help" | "-h" => {
                println!(
                    "weight-audit-demo [--out DIR] [--tamper] [--verify-only]\n\
                     \n\
                     Builds the audit tree in DIR (default: kit-demo), verifies it in\n\
                     process, and exits 0 only when the verification is clean.\n\
                     \n\
                     With --tamper the demo flips one byte of {TREE_ROOT}/{TAMPER_TARGET}\n\
                     after writing the tree and shows the failing verification."
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(Args {
        out,
        tamper,
        verify_only,
    })
}

/// Run the demo.
fn run() -> Result<ExitCode, PipelineError> {
    let args = parse_args().map_err(|detail| PipelineError::Fixture { detail })?;

    if !args.verify_only {
        let artifacts = run_pipeline(&PipelineOptions::default())?;
        write_demo_tree(&args.out, &artifacts)?;
        println!(
            "wrote {} artifacts + manifest.mav under {}",
            artifacts.lanes.len() + 5,
            args.out.display()
        );
        println!(
            "  actors: {:?}, records: {}, applied regions: {}, conflicts: {}, certified blocks: {}",
            artifacts.report.actors,
            artifacts.report.records,
            artifacts.report.applied_regions,
            artifacts.report.conflicts,
            artifacts.report.certified_blocks
        );
        println!(
            "  accumulated certified error: {} (budget {})",
            artifacts.report.accumulated_error_scaled, artifacts.report.budget_scaled
        );
    }

    if args.tamper {
        tamper(&args.out)?;
    }

    let outcome = verify_demo_tree(&args.out)?;
    print!("{}", outcome.text);
    if outcome.ok {
        println!("verification: clean ({} warning(s))", outcome.warnings);
        Ok(ExitCode::SUCCESS)
    } else {
        eprintln!("verification: {} error(s)", outcome.errors);
        Ok(ExitCode::from(1))
    }
}

/// Flip one byte of one artifact, in place.
fn tamper(root: &Path) -> Result<(), PipelineError> {
    let path = root.join(TREE_ROOT).join(TAMPER_TARGET);
    let mut bytes = fs::read(&path).map_err(|e| PipelineError::Io {
        path: path.display().to_string(),
        detail: e.to_string(),
    })?;
    if bytes.is_empty() {
        return Err(PipelineError::Io {
            path: path.display().to_string(),
            detail: "the file is empty".to_string(),
        });
    }
    let last = bytes.len() - 1;
    bytes[last] ^= 0x01;
    fs::write(&path, &bytes).map_err(|e| PipelineError::Io {
        path: path.display().to_string(),
        detail: e.to_string(),
    })?;
    println!("tampered: flipped one bit in {}", path.display());
    Ok(())
}
