use crate::domain::token::TokenEntry;

pub const CATCH_ALL_SCORE: u32 = 0;
pub const WILDCARD_BASE: u32 = 100;
pub const EXACT_BASE: u32 = 10_000;

pub fn glob_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star: Option<usize> = None;
    let mut mark = 0usize;

    while ti < text.len() {
        if pi < pattern.len() && pattern[pi] != '*' && pattern[pi] == text[ti] {
            pi += 1;
            ti += 1;
        } else if pi < pattern.len() && pattern[pi] == '*' {
            star = Some(pi);
            pi += 1;
            mark = ti;
        } else if let Some(star_index) = star {
            pi = star_index + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < pattern.len() && pattern[pi] == '*' {
        pi += 1;
    }
    pi == pattern.len()
}

pub fn pattern_specificity(pattern: &str, repo: Option<&str>) -> Option<u32> {
    if pattern == "*" {
        return Some(CATCH_ALL_SCORE);
    }
    let repo = repo?;
    if !pattern.contains('*') {
        return (pattern == repo).then_some(EXACT_BASE + pattern.chars().count() as u32);
    }
    if glob_match(pattern, repo) {
        let literals = pattern.chars().filter(|c| *c != '*').count() as u32;
        Some(WILDCARD_BASE + literals)
    } else {
        None
    }
}

pub fn entry_specificity(entry: &TokenEntry, repo: Option<&str>) -> Option<u32> {
    if entry.repos.is_empty() {
        return Some(CATCH_ALL_SCORE);
    }
    entry
        .repos
        .iter()
        .filter_map(|pattern| pattern_specificity(pattern, repo))
        .max()
}
