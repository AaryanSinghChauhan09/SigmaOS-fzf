# STATUS — SigmaOS-fzf

## State

**Beta** — working non-interactive fuzzy filter; library scoring + CLI
verified by unit and integration tests.

## Implemented

- `fuzzy_score`: DP subsequence matcher with boundary/consecutive bonuses
  and linear gap penalties (O(m·n) time, O(n) space)
- `exact_score` / `prefix_score`: substring and anchored matching
- Smart-case detection (all-lowercase query → insensitive)
- `rank()`: score-sorted, length+order stable tie-break, optional limit
- CLI: stdin→stdout filter with `-q/-e/-p/-n/--delimiter/--nth/--with-nth`

## Verification

- `cargo test`: 16 tests green — DP ordering invariants (consecutive >
  scattered, boundary > mid-string, smart-case), binary-level stdin/stdout
  tests for every flag
- `cargo clippy --all-targets --all-features -- -D warnings`: clean
- `cargo fmt --check`: clean
- Live: `git ls-files | sigmaos-fzf -q rs` ranks `src/lib.rs`/`src/main.rs`/
  `tests/integration_test.rs` correctly

## Known limitations

- Filter-only; no interactive TUI (that is a separate component scope)
- Scoring weights are fzf-inspired approximations, not identical tuning
- No `--bind` actions, preview, or tmux popup integration

## Next milestones

- Optional interactive picker mode (crossterm) behind a feature flag
- `--nth` ranges (`2..4`) and negative indexes
- Schema for fzf-compatible `--filter` batch usage in scripts
