//! End-to-end tests of the command-line program. Every test points EXPENSES_FILE to its own
//! temporary file, so the user's real data file is never touched.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

/// A temporary directory, unique for each test, removed when the test ends.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        let dir = std::env::temp_dir().join(format!(
            "dm-pilot-expenses-cli-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }

    fn file(&self) -> PathBuf {
        self.0.join("expenses.tsv")
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_dm-pilot-expenses"))
            .args(args)
            .env("EXPENSES_FILE", self.file())
            .output()
            .unwrap()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

/// Recorded expenses are listed sorted by date.
#[test]
fn add_then_list() {
    let dir = TempDir::new("add-then-list");
    let added = dir.run(&["add", "18,40", "2026-02-10", "groceries"]);
    assert!(added.status.success(), "{}", stderr(&added));
    assert_eq!(stdout(&added), "Recorded: 2026-02-10  18.40  groceries\n");
    assert!(
        dir.run(&["add", "3.50", "2026-02-01", "coffee"])
            .status
            .success()
    );

    let listed = dir.run(&["list"]);
    assert!(listed.status.success(), "{}", stderr(&listed));
    assert_eq!(
        stdout(&listed),
        "2026-02-01   3.50  coffee\n2026-02-10  18.40  groceries\n"
    );
}

/// Listing before anything is recorded succeeds and says so.
#[test]
fn list_without_data_file() {
    let dir = TempDir::new("list-empty");
    let listed = dir.run(&["list"]);
    assert!(listed.status.success(), "{}", stderr(&listed));
    assert_eq!(stdout(&listed), "No expenses recorded.\n");
}

/// An invalid expense is refused with an error and nothing is written.
#[test]
fn add_rejects_invalid_input() {
    let dir = TempDir::new("add-invalid");
    for args in [
        ["add", "-4", "2026-02-10", "groceries"],
        ["add", "4", "2026-02-30", "groceries"],
        ["add", "4", "2026-02-10", " "],
    ] {
        let added = dir.run(&args);
        assert_eq!(added.status.code(), Some(1), "args {args:?}");
        assert!(stderr(&added).starts_with("error: "), "args {args:?}");
    }
    assert!(!dir.file().exists());
}

/// A malformed data file makes `list` fail with the line number.
#[test]
fn list_reports_malformed_data_file() {
    let dir = TempDir::new("list-malformed");
    fs::write(dir.file(), "2026-02-10\t18.40\tgroceries\nnot an expense\n").unwrap();
    let listed = dir.run(&["list"]);
    assert_eq!(listed.status.code(), Some(1));
    assert!(stderr(&listed).contains("line 2"), "{}", stderr(&listed));
}

/// Unknown commands and wrong argument counts print the usage with exit code 2.
#[test]
fn wrong_usage_prints_usage() {
    let dir = TempDir::new("usage");
    for args in [
        &[][..],
        &["delete"],
        &["add", "4", "2026-02-10"],
        &["list", "all"],
    ] {
        let output = dir.run(args);
        assert_eq!(output.status.code(), Some(2), "args {args:?}");
        assert!(stderr(&output).starts_with("Usage:"), "args {args:?}");
    }
}

/// `help`, `--help` and `-h` print the usage on standard output and succeed.
#[test]
fn help_prints_usage() {
    let dir = TempDir::new("help");
    for flag in ["help", "--help", "-h"] {
        let output = dir.run(&[flag]);
        assert!(output.status.success(), "flag {flag}");
        assert!(stdout(&output).starts_with("Usage:"), "flag {flag}");
        assert_eq!(stderr(&output), "", "flag {flag}");
    }
}
