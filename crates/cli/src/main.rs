//! OSRI command line. `train` runs the tiny trainer on one fixed batch (stage B13); the config-file
//! form `train configs/tiny.toml` arrives in group F.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;
use train::{FixedBatchSettings, train_on_fixed_batch};

const USAGE: &str = "usage:
  cli                      print the version
  cli train --file PATH [--steps N] [--batch N] [--seq N] [--seed N] [--lr X]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {
            println!("osri {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("train") => match run_train(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("error: {message}\n{USAGE}");
                ExitCode::FAILURE
            }
        },
        Some(_) => {
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn parse_flags(args: &[String]) -> Result<(PathBuf, FixedBatchSettings), String> {
    let mut file = None;
    let mut settings = FixedBatchSettings::default();
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let value = args
            .get(i + 1)
            .ok_or_else(|| format!("{flag} needs a value"))?;
        let bad = |what: &str| format!("{flag}: {value:?} is not a valid {what}");
        match flag {
            "--file" => file = Some(PathBuf::from(value)),
            "--steps" => settings.steps = value.parse().map_err(|_| bad("number"))?,
            "--batch" => settings.batch_size = value.parse().map_err(|_| bad("number"))?,
            "--seq" => settings.seq_len = value.parse().map_err(|_| bad("number"))?,
            "--seed" => settings.seed = value.parse().map_err(|_| bad("number"))?,
            "--lr" => settings.learning_rate = value.parse().map_err(|_| bad("number"))?,
            other => return Err(format!("unknown option {other}")),
        }
        i += 2;
    }
    Ok((file.ok_or("--file is required")?, settings))
}

fn run_train(args: &[String]) -> Result<(), String> {
    let (file, settings) = parse_flags(args)?;
    let text =
        data::read_bytes(&file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
    println!(
        "training on {} bytes from {} ({} steps, batch {}x{}, seed {}, lr {})",
        text.len(),
        file.display(),
        settings.steps,
        settings.batch_size,
        settings.seq_len,
        settings.seed,
        settings.learning_rate
    );
    let start = Instant::now();
    train_on_fixed_batch(&text, &settings, |step, loss| {
        println!(
            "step {step} loss {loss:.4} time {:.1}s",
            start.elapsed().as_secs_f32()
        );
    })?;
    Ok(())
}
