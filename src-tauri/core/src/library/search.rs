//! Lesson search: every query word must match somewhere; better matches
//! (titles, word starts) rank higher.

use super::{Chapter, Class, Index, Lesson, Subject};

/// One search result with the context needed to display and open it.
#[derive(Debug, Clone, Copy)]
pub struct SearchHit<'a> {
    pub class: &'a Class,
    pub subject: &'a Subject,
    pub chapter: &'a Chapter,
    pub lesson: &'a Lesson,
    pub score: u32,
}

/// A lesson's precomputed, normalised searchable text.
#[derive(Debug, Clone)]
pub(super) struct SearchDoc {
    /// Indexes of class, subject, chapter and lesson in the tree.
    at: (usize, usize, usize, usize),
    title: String,
    chapter_title: String,
    subject: String,
    teacher: String,
    number: String,
    class: String,
}

/// Builds search documents in display order.
pub(super) fn build_docs(classes: &[Class]) -> Vec<SearchDoc> {
    let mut docs = Vec::new();
    for (ci, c) in classes.iter().enumerate() {
        for (si, s) in c.subjects.iter().enumerate() {
            for (chi, ch) in s.chapters.iter().enumerate() {
                for (li, l) in ch.lessons.iter().enumerate() {
                    docs.push(SearchDoc {
                        at: (ci, si, chi, li),
                        title: normalize(&l.title),
                        chapter_title: normalize(&ch.title),
                        subject: normalize(&s.name),
                        teacher: normalize(&l.teacher),
                        number: l.number.clone(),
                        class: c.number.to_string(),
                    });
                }
            }
        }
    }
    docs
}

impl Index {
    /// Returns lessons matching every word of `query`, best first, and the
    /// total number of matches. Words can match the lesson title, chapter,
    /// subject, teacher, class ("class 8" or "8") or lesson number ("1.2").
    /// `limit` 0 means no limit.
    pub fn search(&self, query: &str, limit: usize) -> (Vec<SearchHit<'_>>, usize) {
        let normalized = normalize(query);
        // "class 8" is a common phrasing; "class" itself is a filler word.
        let terms: Vec<&str> = normalized
            .split_whitespace()
            .filter(|t| *t != "class")
            .collect();
        if terms.is_empty() {
            return (Vec::new(), 0);
        }
        let mut matches: Vec<(usize, u32)> = self
            .search
            .iter()
            .enumerate()
            .filter_map(|(order, d)| {
                let mut score = 0;
                for t in &terms {
                    let s = d.term_score(t);
                    if s == 0 {
                        return None;
                    }
                    score += s;
                }
                Some((order, score))
            })
            .collect();
        matches.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let total = matches.len();
        if limit > 0 {
            matches.truncate(limit);
        }
        let hits = matches
            .into_iter()
            .map(|(order, score)| {
                let (ci, si, chi, li) = self.search[order].at;
                let class = &self.classes[ci];
                let subject = &class.subjects[si];
                let chapter = &subject.chapters[chi];
                SearchHit {
                    class,
                    subject,
                    chapter,
                    lesson: &chapter.lessons[li],
                    score,
                }
            })
            .collect();
        (hits, total)
    }
}

impl SearchDoc {
    /// Weights where a term matched; 0 means no match anywhere.
    fn term_score(&self, t: &str) -> u32 {
        let mut best = [
            field_score(&self.title, t, 6),
            field_score(&self.chapter_title, t, 4),
            field_score(&self.subject, t, 3),
            field_score(&self.teacher, t, 3),
        ]
        .into_iter()
        .max()
        .unwrap_or(0);
        if self.number == t || self.number.starts_with(&format!("{t}.")) {
            best = best.max(5);
        }
        if self.class == t {
            best = best.max(2);
        }
        best
    }
}

/// `weight * 2` for a match at the start of a word, `weight` for a match
/// elsewhere, 0 for no match.
fn field_score(field: &str, term: &str, weight: u32) -> u32 {
    let mut found = false;
    for (i, _) in field.match_indices(term) {
        found = true;
        if i == 0 || field[..i].ends_with(' ') {
            return weight * 2;
        }
    }
    if found { weight } else { 0 }
}

/// Lower-cases `s` and turns punctuation into single spaces, so "Mid-term
/// Review" is found by "mid term" or "term". Dots are kept for lesson
/// numbers like "1.2".
pub(super) fn normalize(s: &str) -> String {
    let mut out = String::new();
    let mut space = true;
    for c in s.to_lowercase().chars() {
        if c.is_alphanumeric() || super::is_mark(c) || c == '.' {
            out.push(c);
            space = false;
        } else if !space {
            out.push(' ');
            space = true;
        }
    }
    out.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_text() {
        assert_eq!(normalize("Mid-term  Review!"), "mid term review");
        assert_eq!(normalize("  Lesson 1.2 "), "lesson 1.2");
        assert_eq!(normalize("सन्धि"), "सन्धि");
        assert_eq!(normalize("--"), "");
    }

    #[test]
    fn scores_word_starts_higher() {
        assert_eq!(field_score("mid term review", "term", 3), 6);
        assert_eq!(field_score("midterm", "term", 3), 3);
        assert_eq!(field_score("midterm term", "term", 3), 6);
        assert_eq!(field_score("review", "term", 3), 0);
        assert_eq!(field_score("term", "term", 1), 2);
    }
}
