//! Lesson metadata produced by a pattern, and the number rules shared by the
//! pattern language and the library.

use std::cmp::Ordering;

use serde::Serialize;

/// Distinguishes old and new curriculum content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Syllabus {
    Old,
    New,
}

impl Syllabus {
    /// The API/URL spelling: `"old"` or `"new"`.
    pub fn as_str(self) -> &'static str {
        match self {
            Syllabus::Old => "old",
            Syllabus::New => "new",
        }
    }

    /// Parses the API/URL spelling.
    pub fn from_param(s: &str) -> Option<Syllabus> {
        match s {
            "old" => Some(Syllabus::Old),
            "new" => Some(Syllabus::New),
            _ => None,
        }
    }

    /// Reads the value a pattern left in the `syllabus` field: `OLD` or
    /// `NEW` in any letter case, or empty for new.
    pub fn from_field(s: &str) -> Option<Syllabus> {
        if s.eq_ignore_ascii_case("old") {
            Some(Syllabus::Old)
        } else if s.is_empty() || s.eq_ignore_ascii_case("new") {
            Some(Syllabus::New)
        } else {
            None
        }
    }
}

/// The metadata a pattern extracted from one file name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub teacher: String,
    /// Lesson number as written, e.g. `"1.10"`; may be empty.
    pub lesson: String,
    pub chapter: u32,
    pub chapter_title: String,
    pub lesson_title: String,
    pub subject: String,
    pub syllabus: Syllabus,
    pub class: u32,
    /// Things that parsed but are probably mistakes.
    pub warnings: Vec<String>,
}

/// Splits a path or file name into its base-name stem and extension.
/// Returns `None` when there is no extension or nothing before it.
pub fn split_file_name(name: &str) -> Option<(&str, &str)> {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let dot = base.rfind('.')?;
    let (stem, ext) = (&base[..dot], &base[dot + 1..]);
    (!stem.is_empty() && !ext.is_empty()).then_some((stem, ext))
}

/// Parses a lesson number such as `1.2`: a finite, non-negative number below
/// 2^31. The written form is kept elsewhere; this is only for validation and
/// chapter numbers.
pub fn parse_lesson_number(s: &str) -> Option<f64> {
    let n: f64 = s.trim().parse().ok()?;
    (n.is_finite() && n >= 0.0 && n < i32::MAX as f64).then_some(n)
}

/// Parses a whole number with an optional sign, like `8`, `+9` or `09`.
pub fn parse_whole_number(s: &str) -> Option<i64> {
    s.trim().parse().ok()
}

/// Splits `MAJOR[.MINOR]` into its parts.
pub fn split_lesson_number(s: &str) -> Option<(i64, i64)> {
    match s.split_once('.') {
        None => Some((s.parse().ok()?, 0)),
        Some((major, minor)) => Some((major.parse().ok()?, minor.parse().ok()?)),
    }
}

/// Orders lesson numbers like versions: `1.2 < 1.10 < 2`. Numbers that are
/// not `MAJOR[.MINOR]` (including empty ones) sort after all others, as
/// plain strings.
pub fn compare_lesson_numbers(a: &str, b: &str) -> Ordering {
    match (split_lesson_number(a), split_lesson_number(b)) {
        (Some(x), Some(y)) => x.cmp(&y),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => a.cmp(b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syllabus_spellings() {
        assert_eq!(Syllabus::Old.as_str(), "old");
        assert_eq!(Syllabus::New.as_str(), "new");
        assert_eq!(Syllabus::from_param("old"), Some(Syllabus::Old));
        assert_eq!(Syllabus::from_param("new"), Some(Syllabus::New));
        assert_eq!(Syllabus::from_param("OLD"), None);
        for (v, want) in [
            ("OLD", Some(Syllabus::Old)),
            ("old", Some(Syllabus::Old)),
            ("Old", Some(Syllabus::Old)),
            ("NEW", Some(Syllabus::New)),
            ("new", Some(Syllabus::New)),
            ("", Some(Syllabus::New)),
            ("NEWW", None),
        ] {
            assert_eq!(Syllabus::from_field(v), want, "{v}");
        }
        assert_eq!(serde_json::to_string(&Syllabus::Old).unwrap(), "\"old\"");
    }

    #[test]
    fn splits_file_names() {
        assert_eq!(split_file_name("a - b.mp4"), Some(("a - b", "mp4")));
        assert_eq!(split_file_name("dir/x.Mp4"), Some(("x", "Mp4")));
        assert_eq!(split_file_name("dir\\x.y.MP4"), Some(("x.y", "MP4")));
        assert_eq!(split_file_name(".mp4"), None);
        assert_eq!(split_file_name("xmp4"), None);
        assert_eq!(split_file_name("x."), None);
    }

    #[test]
    fn lesson_numbers() {
        for ok in ["1.2", "01.05", "3", "+1.5", "1e1", " 2 "] {
            assert!(parse_lesson_number(ok).is_some(), "{ok}");
        }
        for bad in ["NaN", "inf", "-1", "two", "", "2147483648", "1.2.3"] {
            assert!(parse_lesson_number(bad).is_none(), "{bad}");
        }
        assert_eq!(parse_whole_number("+09"), Some(9));
        assert_eq!(parse_whole_number("nine"), None);
        assert_eq!(split_lesson_number("1.10"), Some((1, 10)));
        assert_eq!(split_lesson_number("2"), Some((2, 0)));
        assert_eq!(split_lesson_number("1.x"), None);
        assert_eq!(split_lesson_number("x.1"), None);
        assert_eq!(split_lesson_number("abc"), None);
    }

    #[test]
    fn compares_lesson_numbers_like_versions() {
        let ordered = [
            "1", "1.1", "1.2", "1.10", "2", "2.01", "10.1", "", "1.2.3", "abc",
        ];
        for (i, a) in ordered.iter().enumerate() {
            for (j, b) in ordered.iter().enumerate() {
                assert_eq!(compare_lesson_numbers(a, b), i.cmp(&j), "{a} vs {b}");
            }
        }
    }
}
