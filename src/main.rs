#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS multi-drive parallel USB image flasher CLI (`sigmaos-popsicle`).

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_popsicle_lib::{flash_targets, PopsicleError};

fn print_usage() {
    println!(
        "sigmaos-popsicle — SigmaOS multi-drive USB image flasher\n\
         \n\
         USAGE:\n\
         \tsigmaos-popsicle [--json] [--dry-run|--apply] flash --image <path> [--sha256 <hex>] --target <dev1> [--target <dev2> ...]\n\
         \t--help"
    );
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let mut i = 0;
    while i + 1 < args.len() {
        if args[i] == flag {
            return Some(args[i + 1].clone());
        }
        i += 1;
    }
    None
}

fn flag_values(args: &[String], flag: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < args.len() {
        if args[i] == flag {
            out.push(PathBuf::from(&args[i + 1]));
            i += 2;
        } else {
            i += 1;
        }
    }
    out
}

fn run(args: &[String]) -> Result<String, PopsicleError> {
    let mut json_mode = false;
    let mut dry_run = true;
    let mut pos: Vec<String> = Vec::new();

    for a in args {
        match a.as_str() {
            "--json" => json_mode = true,
            "--dry-run" => dry_run = true,
            "--apply" => dry_run = false,
            "-h" | "--help" => {
                print_usage();
                return Ok(String::new());
            }
            _ => pos.push(a.clone()),
        }
    }

    if pos.is_empty() {
        print_usage();
        return Ok(String::new());
    }

    let cmd = pos[0].as_str();
    let rest = &pos[1..];

    match cmd {
        "flash" => {
            let img = flag_value(rest, "--image")
                .ok_or_else(|| PopsicleError::Validation("missing --image".into()))?;
            let sha = flag_value(rest, "--sha256");
            let targets = flag_values(rest, "--target");
            let res = flash_targets(&PathBuf::from(img), sha.as_deref(), &targets, dry_run)?;
            if json_mode {
                let items: Vec<String> = res
                    .iter()
                    .map(|r| {
                        format!(
                            "{{\"target\":\"{}\",\"bytes\":{},\"sha256\":\"{}\",\"dry_run\":{}}}",
                            json_escape(&r.target),
                            r.bytes_written,
                            r.sha256,
                            r.dry_run
                        )
                    })
                    .collect();
                Ok(format!("{{\"results\":[{}]}}", items.join(",")))
            } else {
                Ok(res
                    .iter()
                    .map(|r| {
                        format!(
                            "{} -> bytes={} sha256={} dry_run={}",
                            r.target, r.bytes_written, r.sha256, r.dry_run
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
        }
        other => Err(PopsicleError::Validation(format!(
            "unknown subcommand '{other}'"
        ))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            if !out.is_empty() {
                println!("{out}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
