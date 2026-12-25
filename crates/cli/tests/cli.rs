//! Runs the real program, as a user would.

use std::process::Command;

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_cli"))
}

const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/tiny.txt");

#[test]
fn no_arguments_prints_the_version() {
    let out = cli().output().unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "osri 0.1.0");
}

#[test]
fn train_runs_the_requested_number_of_steps() {
    let out = cli()
        .args(["train", "--file", SAMPLE, "--steps", "3"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let steps: Vec<&str> = stdout.lines().filter(|l| l.starts_with("step ")).collect();
    assert_eq!(steps.len(), 3, "{stdout}");
    assert!(steps[0].starts_with("step 1 loss "));
    assert!(steps[2].starts_with("step 3 loss "));
    assert!(steps[2].contains("time "));
}

#[test]
fn train_without_a_file_is_an_error() {
    let out = cli().args(["train", "--steps", "3"]).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("--file is required"));
}
