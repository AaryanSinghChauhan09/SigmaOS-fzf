# SigmaOS-fzf

FZF fuzzy finder — fuzzy match scoring, stdin filter, ranked output

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `fuzzy-match`, `stdin-filter`, `field-selection`, `smart-case`
- **Depends on:** none declared
- **Test evidence:** `cargo test: 16 tests green (8 unit + 8 binary integration); clippy -D warnings clean`
- **Next milestone:** Interactive TUI picker mode; fzf-compatible --bind actions

## Overview

FZF-style fuzzy finder for SigmaOS — ranks stdin lines against a query using
subsequence matching with positional bonuses, in the spirit of junegunn/fzf.

## Features

- **Fuzzy mode** (default): subsequence match scored by a DP over match
  positions — bonuses for consecutive runs, word boundaries (start of
  string, after separators, camelCase humps); penalties for gap start and
  gap extension. O(pattern × text) time, O(text) space.
- **Smart case** (fzf rule): an all-lowercase query matches
  case-insensitively; any uppercase makes the whole query case-sensitive.
- **Exact mode** (`--exact`): case-insensitive substring; shorter texts and
  earlier match positions rank higher.
- **Prefix mode** (`--prefix`): match must begin at position 0.
- **Field selection**: `--delimiter` + `--nth` restrict matching to chosen
  fields (e.g. match only filenames in `path:line:content`); `--with-nth`
  controls which fields are printed.
- **Stable ranking**: ties break on shorter text, then input order.

## Usage

```sh
# fuzzy filter
git ls-files | sigmaos-fzf -q rs

# exact substring
ps aux | sigmaos-fzf -q nginx --exact

# top 5 prefix matches
ls /usr/bin | sigmaos-fzf -q py --prefix --limit 5

# match on field 1 of colon-delimited input, print whole line
grep -rn foo src/ | sigmaos-fzf -q bar --delimiter : --nth 1
```

## Options

| Flag | Meaning |
|---|---|
| `-q, --query STR` | filter query (empty = all lines) |
| `-e, --exact` | substring match instead of fuzzy |
| `-p, --prefix` | prefix match instead of fuzzy |
| `-n, --limit N` | max results (`0` = unlimited) |
| `--delimiter C` | field separator for `--nth`/`--with-nth` |
| `--nth LIST` | 1-based fields to match against (comma list) |
| `--with-nth LIST` | 1-based fields to print (default: whole line) |

## Development

```sh
cargo build
cargo test          # 16 tests: unit scoring + binary-level integration
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

## Known limitations

- Non-interactive filter only — no TUI, no preview pane, no multi-select.
- Scoring constants are fzf-inspired, not bit-identical to fzf's tuned
  weights; relative ordering is equivalent for typical queries.
- `--nth` field splitting is delimiter/whitespace based; no regex fields.
- No command execution on selection (`--bind`), no tmux integration.

## See Also

- `SigmaOS-pandoc` — document conversion CLI
- `SigmaOS-plocate` — file-name index/search

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-fzf)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
