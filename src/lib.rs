#![forbid(unsafe_code)]
//! FZF-style fuzzy finder for SigmaOS.
//!
//! Ranks lines against a query using subsequence matching with positional
//! bonuses (boundaries, consecutive runs) and gap penalties, in the spirit of
//! fzf's V1 scoring. Supports smart-case fuzzy, exact substring, and prefix
//! modes. Pure functions over string slices — no TTY, no external deps.

/// Match algorithm selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MatchMode {
    /// Subsequence fuzzy match with bonus/penalty scoring (fzf default).
    #[default]
    Fuzzy,
    /// Case-insensitive substring match.
    Exact,
    /// Case-insensitive prefix match.
    Prefix,
}

// Scoring constants (fzf-V1-inspired magnitudes).
const SCORE_MATCH: i64 = 16;
const BONUS_BOUNDARY: i64 = 8;
const BONUS_CONSECUTIVE: i64 = 4;
const PENALTY_GAP_START: i64 = -3;
const PENALTY_GAP_EXT: i64 = -1;
const NEG: i64 = i64::MIN / 4;

/// One ranked result: index into the input lines and its score.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ranked {
    pub index: usize,
    pub score: i64,
}

/// Smart-case rule (fzf behaviour): an all-lowercase pattern matches
/// case-insensitively; any uppercase makes the whole pattern case-sensitive.
fn case_sensitive(pattern: &str) -> bool {
    pattern.chars().any(|c| c.is_uppercase())
}

fn chars_eq(a: char, b: char, sensitive: bool) -> bool {
    if sensitive {
        a == b
    } else {
        a.to_lowercase().eq(b.to_lowercase())
    }
}

/// True when text position `j` begins a "word": start of string, after a
/// non-alphanumeric separator, or a camelCase hump.
fn is_boundary(text: &[char], j: usize) -> bool {
    if j == 0 {
        return true;
    }
    let prev = text[j - 1];
    let cur = text[j];
    !prev.is_alphanumeric() || (prev.is_lowercase() && cur.is_uppercase())
}

/// Fuzzy subsequence score via DP. Returns None when `pattern` is not a
/// subsequence of `text`. Score is higher = better.
///
/// `B[i][j]` = best score with pattern[i] matched exactly at text[j].
/// `E[i][j]` = best score for pattern[..=i] inside text[..=j] with trailing
/// gaps unpunished (equivalent to max over k<=j of B[i][k]).
/// Internal gaps cost PENALTY_GAP_START + PENALTY_GAP_EXT per extra char.
pub fn fuzzy_score(pattern: &str, text: &str) -> Option<i64> {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    if p.is_empty() {
        return Some(0);
    }
    if p.len() > t.len() {
        return None;
    }
    let sensitive = case_sensitive(pattern);
    let m = p.len();
    let n = t.len();

    // Previous row state: only exact-end scores are needed — transitions
    // penalize gaps from the true last-match position.
    let mut prev_b = vec![NEG; n]; // B[i-1][*]

    for (i, &pc) in p.iter().enumerate() {
        let mut e = vec![NEG; n];
        let mut b = vec![NEG; n];
        // Running max of (B[i-1][k] - GAP_EXT*k) over k <= j-2 — the gap
        // penalty depends on the *exact* last-match position k, so only
        // exact-end scores B are eligible transition sources.
        let mut run_max = NEG;
        for j in 0..n {
            if chars_eq(pc, t[j], sensitive) {
                let mut best = NEG;
                if i == 0 {
                    best = 0;
                } else {
                    // Consecutive: previous pattern char at j-1.
                    if j > 0 && prev_b[j - 1] > NEG / 2 {
                        best = best.max(prev_b[j - 1] + BONUS_CONSECUTIVE);
                    }
                    if j >= 2 && run_max > NEG / 2 {
                        best = best.max(
                            run_max + PENALTY_GAP_EXT * j as i64 - 2 * PENALTY_GAP_EXT
                                + PENALTY_GAP_START,
                        );
                    }
                }
                if best > NEG / 2 {
                    let mut s = best + SCORE_MATCH;
                    if is_boundary(&t, j) {
                        s += BONUS_BOUNDARY;
                    }
                    b[j] = s;
                }
            }
            e[j] = if j == 0 { b[0] } else { e[j - 1].max(b[j]) };
            // Extend the window to k = j-1 for the next column (eligible when
            // scanning column j+1, which requires k <= j-1).
            if i > 0 && j >= 1 {
                let k = j - 1;
                let cand = prev_b[k].saturating_sub(PENALTY_GAP_EXT * k as i64);
                run_max = run_max.max(cand);
            }
        }
        if i == m - 1 {
            // Trailing gaps free → E is the final score.
            return if e[n - 1] > NEG / 2 {
                Some(e[n - 1])
            } else {
                None
            };
        }
        prev_b = b;
    }
    None
}

/// Exact substring score: longer texts score lower; earlier match scores
/// higher. Returns None when `pattern` is not a substring of `text`.
pub fn exact_score(pattern: &str, text: &str) -> Option<i64> {
    let sensitive = case_sensitive(pattern);
    let hay: Vec<char> = text.chars().collect();
    let needle: Vec<char> = pattern.chars().collect();
    if needle.is_empty() {
        return Some(0);
    }
    if needle.len() > hay.len() {
        return None;
    }
    for start in 0..=hay.len() - needle.len() {
        if (0..needle.len()).all(|k| chars_eq(needle[k], hay[start + k], sensitive)) {
            let pos_bonus = (hay.len() - needle.len() - start) as i64;
            let len_penalty = (hay.len() - needle.len()) as i64;
            return Some(1000 - len_penalty * 2 - pos_bonus);
        }
    }
    None
}

/// Prefix score: match must start at position 0.
pub fn prefix_score(pattern: &str, text: &str) -> Option<i64> {
    let sensitive = case_sensitive(pattern);
    let t: Vec<char> = text.chars().collect();
    let p: Vec<char> = pattern.chars().collect();
    if p.len() > t.len() {
        return None;
    }
    if (0..p.len()).all(|k| chars_eq(p[k], t[k], sensitive)) {
        Some(1000 - (t.len() - p.len()) as i64)
    } else {
        None
    }
}

/// Scores one line under the given mode.
pub fn score_line(pattern: &str, text: &str, mode: MatchMode) -> Option<i64> {
    match mode {
        MatchMode::Fuzzy => fuzzy_score(pattern, text),
        MatchMode::Exact => exact_score(pattern, text),
        MatchMode::Prefix => prefix_score(pattern, text),
    }
}

/// Ranks `lines` against `pattern`, best first.
///
/// Ties break on shorter text, then original line order (stable). An empty
/// pattern ranks all lines equally in input order. Returns at most `limit`
/// entries (0 = unlimited).
pub fn rank<'a, I>(pattern: &str, mode: MatchMode, lines: I, limit: usize) -> Vec<Ranked>
where
    I: IntoIterator<Item = &'a str>,
{
    let mut scored: Vec<(usize, i64, usize)> = Vec::new();
    for (idx, line) in lines.into_iter().enumerate() {
        if let Some(s) = score_line(pattern, line, mode) {
            scored.push((idx, s, line.chars().count()));
        }
    }
    scored.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)).then(a.0.cmp(&b.0)));
    if limit > 0 {
        scored.truncate(limit);
    }
    scored
        .into_iter()
        .map(|(index, score, _)| Ranked { index, score })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subsequence_required() {
        assert!(fuzzy_score("abc", "axbxc").is_some());
        assert!(fuzzy_score("abc", "acb").is_none());
        assert!(fuzzy_score("toolong", "short").is_none());
    }

    #[test]
    fn consecutive_beats_scattered() {
        let consec = fuzzy_score("abc", "xxabcxx").unwrap();
        let scattered = fuzzy_score("abc", "axbxcx").unwrap();
        assert!(consec > scattered, "{consec} vs {scattered}");
    }

    #[test]
    fn boundary_bonus() {
        let boundary = fuzzy_score("fb", "foo/bar").unwrap();
        let mid = fuzzy_score("fb", "afbxcb").unwrap();
        assert!(boundary > mid);
    }

    #[test]
    fn smart_case() {
        // all-lowercase pattern → case-insensitive
        assert!(fuzzy_score("fb", "FooBar").is_some());
        // uppercase in pattern → case-sensitive
        assert!(fuzzy_score("FB", "foobar").is_none());
        assert!(fuzzy_score("FB", "FooBar").is_some());
    }

    #[test]
    fn camel_boundary() {
        // 'B' in FooBar is a camel hump → boundary bonus
        let camel = fuzzy_score("b", "FooBar").unwrap();
        let plain = fuzzy_score("b", "fooxbar").unwrap();
        assert!(camel > plain);
    }

    #[test]
    fn exact_and_prefix() {
        assert!(exact_score("oo", "foo").is_some());
        assert!(exact_score("zz", "foo").is_none());
        assert!(prefix_score("fo", "foo").is_some());
        assert!(prefix_score("oo", "foo").is_none());
    }

    #[test]
    fn rank_orders_and_limits() {
        let lines = ["foo/bar", "baz", "foo_baz", "qux"];
        let r = rank("fb", MatchMode::Fuzzy, lines.iter().copied(), 0);
        assert_eq!(r[0].index, 0); // "foo/bar" — boundary match on 'b'
        let r2 = rank("fb", MatchMode::Fuzzy, lines.iter().copied(), 1);
        assert_eq!(r2.len(), 1);
        assert_eq!(r2[0].index, 0);
    }

    #[test]
    fn empty_pattern_keeps_order() {
        let lines = ["c", "a", "b"];
        let r = rank("", MatchMode::Fuzzy, lines.iter().copied(), 0);
        assert_eq!(r.len(), 3);
        assert_eq!(r[0].index, 0);
    }
}
