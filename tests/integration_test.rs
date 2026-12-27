//! Integration tests for sigmaos-fzf — binary-level stdin/stdout checks.

use std::io::Write;
use std::process::{Command, Stdio};

fn run_fzf(input: &str, args: &[&str]) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_sigmaos-fzf"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn sigmaos-fzf");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn fuzzy_ranking_orders_results() {
    let input = "foo/bar\nbaz\nfoo_baz\nqux\n";
    let out = run_fzf(input, &["--query", "fb"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[0], "foo/bar");
    assert!(lines.contains(&"foo_baz"));
    assert!(!lines.contains(&"baz") || lines.len() <= 3);
}

#[test]
fn exact_mode_filters_substring() {
    let input = "hello world\nfoo bar\nHELLO again\n";
    let out = run_fzf(input, &["--query", "hello", "--exact"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines.contains(&"hello world"));
    assert!(lines.contains(&"HELLO again")); // smart-case: all-lower query → insensitive
}

#[test]
fn case_sensitive_query() {
    let input = "hello\nHELLO\nHello\n";
    let out = run_fzf(input, &["--query", "HELLO", "--exact"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines, vec!["HELLO"]);
}

#[test]
fn prefix_mode() {
    let input = "foobar\nbarfoo\nfoobaz\n";
    let out = run_fzf(input, &["--query", "foo", "--prefix"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines.contains(&"foobar"));
    assert!(lines.contains(&"foobaz"));
}

#[test]
fn limit_caps_results() {
    let input = "aa\nab\nac\nad\nae\n";
    let out = run_fzf(input, &["--query", "a", "--limit", "2"]);
    assert_eq!(out.lines().count(), 2);
}

#[test]
fn nth_field_matching() {
    let input = "src/main.rs:10:fn main\nsrc/lib.rs:5:pub fn lib\ndocs/readme.md:1:# Docs\n";
    // Match only field 1 (filename), query "readme"
    let out = run_fzf(
        input,
        &["--query", "readme", "--delimiter", ":", "--nth", "1"],
    );
    assert_eq!(out.lines().count(), 1);
    assert!(out.contains("docs/readme.md"));
}

#[test]
fn empty_query_passes_everything() {
    let input = "b\na\nc\n";
    let out = run_fzf(input, &[]);
    assert_eq!(out.lines().count(), 3);
}

#[test]
fn version_flag() {
    let out = Command::new(env!("CARGO_BIN_EXE_sigmaos-fzf"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("sigmaos-fzf"));
}
