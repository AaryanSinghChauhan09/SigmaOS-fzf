#![forbid(unsafe_code)]
//! sigmaos-fzf — FZF-style fuzzy finder CLI.
//!
//! Reads lines on stdin, ranks them against a query, prints matches best-first.
//!
//! usage: sigmaos-fzf [--query Q] [--exact|--prefix] [--limit N] [--delimiter D] [--nth I,J]

use sigmaos_fzf_lib::{rank, MatchMode, Ranked};
use std::io::{self, BufRead, Write};

fn usage() -> ! {
    eprintln!(
        "usage: sigmaos-fzf [options]\n\
         \n\
         options:\n\
         \x20 -q, --query STR      filter query (default: all lines)\n\
         \x20 -e, --exact           exact substring match\n\
         \x20 -p, --prefix          prefix match\n\
         \x20 -n, --limit N         max results (0 = all)\n\
         \x20 --delimiter C         field delimiter for --nth (default: none)\n\
         \x20 --nth LIST            1-based field indexes to match against\n\
         \x20 --with-nth LIST       fields to print (default: whole line)\n\
         \x20 --version             print version\n\
         \n\
         reads lines from stdin; prints ranked matches to stdout."
    );
    std::process::exit(2);
}

struct Opts {
    query: String,
    mode: MatchMode,
    limit: usize,
    delimiter: Option<char>,
    nth: Vec<usize>,
    with_nth: Vec<usize>,
}

fn parse_list(s: &str) -> Vec<usize> {
    s.split(',')
        .filter_map(|p| p.trim().parse::<usize>().ok())
        .collect()
}

fn parse_args(args: &[String]) -> Opts {
    let mut o = Opts {
        query: String::new(),
        mode: MatchMode::default(),
        limit: 0,
        delimiter: None,
        nth: Vec::new(),
        with_nth: Vec::new(),
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-q" | "--query" => {
                i += 1;
                o.query = args.get(i).cloned().unwrap_or_default();
            }
            "-e" | "--exact" => o.mode = MatchMode::Exact,
            "-p" | "--prefix" => o.mode = MatchMode::Prefix,
            "-n" | "--limit" => {
                i += 1;
                o.limit = args.get(i).and_then(|v| v.parse().ok()).unwrap_or(0);
            }
            "--delimiter" => {
                i += 1;
                o.delimiter = args.get(i).and_then(|v| v.chars().next());
            }
            "--nth" => {
                i += 1;
                o.nth = args.get(i).map(|v| parse_list(v)).unwrap_or_default();
            }
            "--with-nth" => {
                i += 1;
                o.with_nth = args.get(i).map(|v| parse_list(v)).unwrap_or_default();
            }
            "--version" => {
                println!("sigmaos-fzf {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "-h" | "--help" | "help" => usage(),
            other => {
                eprintln!("sigmaos-fzf: unknown option '{other}'");
                usage();
            }
        }
        i += 1;
    }
    o
}

/// Extract 1-based fields from a line; out-of-range indexes yield empty.
fn fields(line: &str, idxs: &[usize], delim: Option<char>) -> String {
    if idxs.is_empty() {
        return line.to_string();
    }
    let parts: Vec<&str> = match delim {
        Some(d) => line.split(d).collect(),
        None => line.split_whitespace().collect(),
    };
    idxs.iter()
        .filter_map(|&i| {
            if i == 0 || i > parts.len() {
                None
            } else {
                Some(parts[i - 1])
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() {
    let opts = parse_args(&std::env::args().skip(1).collect::<Vec<_>>());
    let stdin = io::stdin();
    let mut lines: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        match line {
            Ok(l) => lines.push(l),
            Err(e) => {
                eprintln!("sigmaos-fzf: stdin read error: {e}");
                std::process::exit(1);
            }
        }
    }

    // Match text = nth fields (or whole line); keep mapping back to original.
    let match_texts: Vec<String> = lines
        .iter()
        .map(|l| fields(l, &opts.nth, opts.delimiter))
        .collect();
    let ranked: Vec<Ranked> = rank(
        &opts.query,
        opts.mode,
        match_texts.iter().map(|s| s.as_str()),
        opts.limit,
    );

    let stdout = io::stdout();
    let mut out = stdout.lock();
    for r in ranked {
        let display = fields(&lines[r.index], &opts.with_nth, opts.delimiter);
        if writeln!(out, "{display}").is_err() {
            std::process::exit(1);
        }
    }
}
