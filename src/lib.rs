use std::collections::BTreeMap;

use serde::Serialize;

/// A simple word-frequency report, ordered by word.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Report {
    pub total_words: usize,
    pub unique_words: usize,
    pub longest_token: String,
    pub counts: BTreeMap<String, usize>,
}

/// Counts whitespace-separated words, ignoring punctuation at their edges.
///
/// Words are lowercased using Unicode case conversion. This is intentionally
/// not a full Unicode word-segmentation or case-folding implementation.
///
/// ```
/// let report = word_lab::analyze("Rust, rust!");
/// assert_eq!(report.total_words, 2);
/// assert_eq!(report.counts.get("rust"), Some(&2));
/// ```
pub fn analyze(text: &str) -> Report {
    let mut counts = BTreeMap::new();
    let mut total_words = 0;
    let mut longest_token = String::new();

    for token in text.split_whitespace() {
        if token.len() > longest_token.len() {
            longest_token = token.to_string();
        }
        let word = token.trim_matches(|c: char| !c.is_alphanumeric());
        if !word.is_empty() {
            *counts.entry(word.to_lowercase()).or_insert(0) += 1;
            total_words += 1;
        }
    }

    Report {
        total_words,
        unique_words: counts.len(),
        longest_token,
        counts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_case_insensitively_and_trims_edges() {
        let report = analyze("Rust, rust! C++ can't");
        assert_eq!(report.total_words, 4);
        assert_eq!(report.unique_words, 3);
        assert_eq!(report.longest_token, "Rust,"); // first found wins tie-breaks
        assert_eq!(report.counts.get("rust"), Some(&2));
        assert_eq!(report.counts.get("c"), Some(&1));
        assert_eq!(report.counts.get("can't"), Some(&1));
    }

    #[test]
    fn exercise_extra_unit_test() {
        let report = analyze("one, ONE two");
        assert_eq!(report.total_words, 3);
        assert_eq!(report.unique_words, 2);
        assert_eq!(report.counts.get("one"), Some(&2));
        assert_eq!(report.counts.get("two"), Some(&1));
    }

    #[test]
    fn ignores_empty_and_punctuation_only_tokens() {
        let report = analyze(" \n !!! ");
        assert_eq!(report.total_words, 0);
        assert!(report.counts.is_empty());
    }

    #[test]
    fn lowercases_unicode_words() {
        let report = analyze("ÉLAN élan");
        assert_eq!(report.counts.get("élan"), Some(&2));
    }
}
