//! Ready-made patterns that can be seeded into a new source.

use serde::Serialize;

/// A named, built-in pattern program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub pattern: &'static str,
}

/// The Deerwalk Learning Center naming convention, compatible with every
/// name the original DLC desktop app accepted.
pub const DLC: Preset = Preset {
    id: "dlc",
    name: "DLC naming convention",
    description: "TEACHER - LESSON NO - CHAPTER TITLE - LESSON TITLE - SUBJECT - OLD|NEW - CLASS.mp4",
    pattern: r#"# Deerwalk Learning Center naming convention:
#   TEACHER - LESSON NO - CHAPTER TITLE - LESSON TITLE - SUBJECT - OLD|NEW - CLASS.mp4
# e.g. Arjun Khatiwada - 1.2 - Factorization - Polynomials in Maths - Mathematics - OLD - 8.mp4
extensions "mp4"

# Older releases split names on every hyphen; that reading is tried first so
# every name that used to work still means the same thing.
match "{teacher}-{lesson}-{chapter_title}-{lesson_title}-{subject}-{syllabus}-{class}[-{rest}]"
# Otherwise split on " - " only, so names may contain hyphens (Ram-Prasad, Mid-term).
match "{teacher} - {lesson} - {chapter_title} - {lesson_title} - {subject} - {syllabus} - {class}[ - {rest}]"

warn "syllabus \"{syllabus}\" is not OLD or NEW, treated as NEW" when not (upper(syllabus) in ["OLD", "NEW"])
let syllabus = "NEW" when not (upper(syllabus) in ["OLD", "NEW"])
warn "teacher is empty" when teacher == ""
warn "chapter title is empty" when chapter_title == ""
warn "lesson title is empty" when lesson_title == ""
warn "subject is empty" when subject == ""
warn "extra part(s) after the class number were ignored: {rest}" when rest != ""
"#,
};

/// A simple folder-free layout for new libraries.
pub const SIMPLE: Preset = Preset {
    id: "simple",
    name: "Class - Subject - Lesson",
    description: "Class 8 - Science - 2.1 - Reflection of Light.mp4",
    pattern: r#"# Class 8 - Science - 2.1 - Reflection of Light.mp4
extensions "mp4", "m4v", "webm"
match "Class {class} - {subject} - {lesson} - {lesson_title}"
let chapter_title = "Chapter {chapter}"
"#,
};

/// Every built-in preset.
pub const ALL: [Preset; 2] = [DLC, SIMPLE];

/// Looks up a preset by id.
pub fn find(id: &str) -> Option<Preset> {
    ALL.into_iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pattern::Pattern;

    #[test]
    fn every_preset_compiles() {
        for p in ALL {
            Pattern::compile(p.pattern).unwrap_or_else(|e| panic!("{}: {e}", p.id));
        }
    }

    #[test]
    fn find_by_id() {
        assert_eq!(find("dlc"), Some(DLC));
        assert_eq!(find("simple"), Some(SIMPLE));
        assert_eq!(find("nope"), None);
    }

    #[test]
    fn simple_preset_reads_its_example() {
        let p = Pattern::compile(SIMPLE.pattern).unwrap();
        let e = p
            .parse("Class 8 - Science - 2.1 - Reflection of Light.webm")
            .unwrap();
        assert_eq!(e.class, 8);
        assert_eq!(e.subject, "Science");
        assert_eq!(e.chapter, 2);
        assert_eq!(e.chapter_title, "Chapter 2");
        assert_eq!(e.lesson_title, "Reflection of Light");
    }
}
