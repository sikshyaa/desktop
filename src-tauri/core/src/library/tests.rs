use std::fs;
use std::path::Path;

use super::report::{check_folder, render};
use super::*;
use crate::pattern::presets;

/// Creates empty files (and their folders) under `root`.
pub(crate) fn touch(root: &Path, names: &[&str]) {
    for name in names {
        let p = root.join(name);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, b"video").unwrap();
    }
}

fn source(id: &str, root: &Path, pattern: &str) -> ScanSource {
    ScanSource {
        id: id.into(),
        name: format!("src-{id}"),
        path: root.to_path_buf(),
        pattern: pattern.into(),
    }
}

const LIBRARY: &[&str] = &[
    "Arjun Khatiwada - 1.2 - Factorization - Polynomials in Maths - Mathematics - OLD - 8 .mp4",
    "Arjun Khatiwada - 1.10 - Factorization - Advanced Polynomials - Mathematics - OLD - 8.mp4",
    "Arjun Khatiwada - 1.1 - Factorization - Intro - Mathematics - OLD - 8.mp4",
    "Class 8/new/Sita Rai - 2.1 - Sets - Mid-term Review - Mathematics - NEW - 8.mp4",
    "Class 8/new/Sita Rai - 1.1 - Algebra - Basics - Mathematics - NEW - 8.mp4",
    "Sita Rai - 2.1 - Light - Reflection - Science - NEW - 9.MP4",
    "Ram Sharma - 4.2 - Vyakaran - सन्धि - नेपाली - NEW - 7 .mp4",
    "notes.txt",
    "._Sita Rai - 2.1 - Light - Reflection - Science - NEW - 9.mp4",
    "random video.mp4",
    "Sita Rai - 2.1 - Light - Reflection - Science - NEWW - 10.mp4",
];

fn dlc_index(root: &Path) -> Index {
    touch(root, LIBRARY);
    build(&[source("a", root, presets::DLC.pattern)])
}

#[test]
fn builds_a_sorted_tree() {
    let dir = tempfile::tempdir().unwrap();
    let x = dlc_index(dir.path());

    let classes: Vec<u32> = x.classes.iter().map(|c| c.number).collect();
    assert_eq!(classes, [7, 8, 9, 10]);
    assert_eq!(x.lesson_count(), 8);
    assert!(x.scanned_at > 0);

    let c8 = x.class(8).unwrap();
    let subjects: Vec<(&str, Syllabus, &str)> = c8
        .subjects
        .iter()
        .map(|s| (s.name.as_str(), s.syllabus, s.slug.as_str()))
        .collect();
    // Same name: new syllabus first.
    assert_eq!(
        subjects,
        [
            ("Mathematics", Syllabus::New, "mathematics-new"),
            ("Mathematics", Syllabus::Old, "mathematics-old"),
        ]
    );
    assert_eq!(c8.lesson_count(), 5);

    let old = c8.subject("mathematics-old").unwrap();
    assert_eq!(old.lesson_count(), 3);
    let numbers: Vec<&str> = old.chapters[0]
        .lessons
        .iter()
        .map(|l| l.number.as_str())
        .collect();
    assert_eq!(numbers, ["1.1", "1.2", "1.10"]);
    assert_eq!(old.chapters[0].title, "Factorization");

    let new = c8.subject("mathematics-new").unwrap();
    let chapters: Vec<(u32, &str)> = new
        .chapters
        .iter()
        .map(|c| (c.number, c.title.as_str()))
        .collect();
    assert_eq!(chapters, [(1, "Algebra"), (2, "Sets")]);
    let lesson = &new.chapters[1].lessons[0];
    assert_eq!(
        lesson.path,
        "Class 8/new/Sita Rai - 2.1 - Sets - Mid-term Review - Mathematics - NEW - 8.mp4"
    );
    assert_eq!(lesson.source_id, "a");
    assert!(c8.subject("nope").is_none());

    let c7 = x.class(7).unwrap();
    assert_eq!(c7.subjects[0].slug, "नेपाली-new");
    assert!(x.class(42).is_none());
}

#[test]
fn reports_skipped_files_and_warnings() {
    let dir = tempfile::tempdir().unwrap();
    let x = dlc_index(dir.path());
    assert_eq!(x.skipped.len(), 1);
    assert_eq!(x.skipped[0].path, "random video.mp4");
    assert_eq!(x.skipped[0].source, "src-a");
    assert!(x.skipped[0].message.contains("does not match"));
    assert_eq!(x.warnings.len(), 1);
    assert!(x.warnings[0].message.contains("NEWW"));
    assert_eq!(x.sources[0].lesson_count, 8);
    assert!(x.sources[0].exists);
    assert_eq!(x.sources[0].error, None);
}

#[test]
fn aggregates_teachers() {
    let dir = tempfile::tempdir().unwrap();
    let x = dlc_index(dir.path());
    let names: Vec<&str> = x.teachers.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["Arjun Khatiwada", "Ram Sharma", "Sita Rai"]);
    let sita = &x.teachers[2];
    assert_eq!(sita.lesson_count, 4);
    assert_eq!(sita.subjects, ["Mathematics", "Science"]);
}

#[test]
fn lesson_ids_are_stable_and_locatable() {
    let dir = tempfile::tempdir().unwrap();
    let x = dlc_index(dir.path());
    let y = build(&[source("a", dir.path(), presets::DLC.pattern)]);
    let lesson = &x.class(9).unwrap().subjects[0].chapters[0].lessons[0];
    assert_eq!(lesson.id.len(), 16);
    let (c, s, ch, l) = y.locate(&lesson.id).unwrap();
    assert_eq!(
        (c.number, s.name.as_str(), ch.number, l.title.as_str()),
        (9, "Science", 2, "Reflection")
    );
    assert_eq!(
        x.lesson_file(&lesson.id).unwrap(),
        dir.path().join(&lesson.path)
    );
    assert!(x.lesson_file("nope").is_none());
    assert_eq!(
        lesson_id(Path::new("a\\b.mp4")),
        lesson_id(Path::new("a/b.mp4"))
    );
}

#[test]
fn duplicate_lessons_are_flagged() {
    let dir = tempfile::tempdir().unwrap();
    touch(
        dir.path(),
        &[
            "a/T - 1.1 - C - L - S - NEW - 8.mp4",
            "b/T - 1.1 - C - L - S - NEW - 8.mp4",
        ],
    );
    let x = build(&[source("a", dir.path(), presets::DLC.pattern)]);
    assert_eq!(x.lesson_count(), 2);
    assert_eq!(x.warnings.len(), 1);
    assert_eq!(x.warnings[0].path, "b/T - 1.1 - C - L - S - NEW - 8.mp4");
    assert_eq!(
        x.warnings[0].message,
        "same lesson as a/T - 1.1 - C - L - S - NEW - 8.mp4"
    );
}

#[test]
fn sources_sharing_a_folder_list_each_file_once() {
    let dir = tempfile::tempdir().unwrap();
    touch(
        dir.path(),
        &[
            "T - 1.1 - C - L - S - NEW - 8.mp4",
            "Class 9 - Science - 1.1 - Light.mp4",
        ],
    );
    let x = build(&[
        source("a", dir.path(), presets::DLC.pattern),
        source("b", dir.path(), presets::SIMPLE.pattern),
        source("c", dir.path(), "match \"Class {class} - {subject} - {_}\""),
    ]);
    assert_eq!(x.lesson_count(), 2);
    assert_eq!(x.sources[0].lesson_count, 1);
    assert_eq!(x.sources[1].lesson_count, 1);
    assert_eq!(x.sources[2].lesson_count, 0);
    let dup: Vec<&Issue> = x
        .warnings
        .iter()
        .filter(|w| w.message.contains("already listed"))
        .collect();
    assert_eq!(dup.len(), 1);
    assert_eq!(dup[0].source, "src-c");
    assert!(dup[0].message.contains("\"src-b\""));
}

#[test]
fn missing_folders_bad_paths_and_bad_patterns() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), &["file.mp4"]);
    let x = build(&[
        source("missing", &dir.path().join("nope"), presets::DLC.pattern),
        source("file", &dir.path().join("file.mp4"), presets::DLC.pattern),
        source("bad", dir.path(), "match \"{grade}\""),
    ]);
    assert!(!x.sources[0].exists);
    assert_eq!(x.sources[0].error, None);
    assert_eq!(x.sources[1].error.as_deref(), Some("not a folder"));
    assert!(
        x.sources[2]
            .error
            .as_deref()
            .unwrap()
            .starts_with("pattern does not compile: line 1")
    );
    assert_eq!(x.lesson_count(), 0);
}

#[test]
fn slugs() {
    assert_eq!(
        slugify("Social Studies & Life Skills"),
        "social-studies-life-skills"
    );
    assert_eq!(slugify("  --  "), "subject");
    assert_eq!(slugify("नेपाली"), "नेपाली");
    assert_eq!(slugify("Café au lait"), "café-au-lait");
    let mut used = BTreeSet::new();
    assert_eq!(unique_slug("a".into(), &mut used), "a");
    assert_eq!(unique_slug("a".into(), &mut used), "a-2");
    assert_eq!(unique_slug("a".into(), &mut used), "a-3");
}

#[test]
fn colliding_subject_slugs_get_suffixes() {
    let dir = tempfile::tempdir().unwrap();
    touch(
        dir.path(),
        &[
            "T - 1 - C - L - Science! - NEW - 8.mp4",
            "T - 1 - C - L - Science - NEW - 8.mp4",
        ],
    );
    let x = build(&[source("a", dir.path(), presets::DLC.pattern)]);
    let slugs: Vec<&str> = x.classes[0]
        .subjects
        .iter()
        .map(|s| s.slug.as_str())
        .collect();
    assert_eq!(slugs, ["science-new", "science-new-2"]);
}

// ------------------------------------------------------------------ search

fn search_titles(x: &Index, q: &str) -> Vec<String> {
    x.search(q, 0)
        .0
        .iter()
        .map(|h| h.lesson.title.clone())
        .collect()
}

#[test]
fn search_matches_every_word() {
    let dir = tempfile::tempdir().unwrap();
    let x = dlc_index(dir.path());
    assert_eq!(search_titles(&x, "mid term"), ["Mid-term Review"]);
    assert_eq!(
        search_titles(&x, "reflection science"),
        ["Reflection", "Reflection"]
    );
    assert!(search_titles(&x, "reflection maths").is_empty());
    assert_eq!(search_titles(&x, "सन्धि"), ["सन्धि"]);
    assert!(x.search("", 0).0.is_empty());
    assert!(x.search("class", 0).0.is_empty());
    assert!(x.search(" -- ", 0).0.is_empty());
}

#[test]
fn search_by_class_number_and_teacher() {
    let dir = tempfile::tempdir().unwrap();
    let x = dlc_index(dir.path());
    let (hits, total) = x.search("class 9", 0);
    assert_eq!(total, 1);
    assert_eq!(hits[0].class.number, 9);
    // "1" matches lesson numbers 1.x (and nothing in class numbers).
    let (hits, _) = x.search("1", 0);
    assert!(hits.iter().all(|h| h.lesson.number.starts_with("1.")));
    assert_eq!(search_titles(&x, "1.10"), ["Advanced Polynomials"]);
    let (hits, _) = x.search("sita", 0);
    assert_eq!(hits.len(), 4);
}

#[test]
fn search_ranks_titles_and_word_starts_first_and_limits() {
    let dir = tempfile::tempdir().unwrap();
    touch(
        dir.path(),
        &[
            "T - 1.1 - Light - Shadows - Science - NEW - 8.mp4",
            "T - 1.2 - Optics - Light Rays - Science - NEW - 8.mp4",
            "T - 1.3 - Optics - Daylight - Science - NEW - 8.mp4",
        ],
    );
    let x = build(&[source("a", dir.path(), presets::DLC.pattern)]);
    let (hits, total) = x.search("light", 2);
    assert_eq!(total, 3);
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].lesson.title, "Light Rays");
    assert_eq!(hits[0].score, 12);
    assert_eq!(hits[1].lesson.title, "Shadows");
    assert_eq!(hits[1].chapter.title, "Light");
    assert_eq!(hits[1].subject.name, "Science");
}

// ------------------------------------------------------------------- views

#[test]
fn class_and_subject_views() {
    let dir = tempfile::tempdir().unwrap();
    let x = dlc_index(dir.path());
    let summaries = x.class_summaries();
    assert_eq!(summaries.len(), 4);
    let c8 = &summaries[1];
    assert_eq!((c8.number, c8.subject_count, c8.lesson_count), (8, 2, 5));
    assert_eq!(c8.syllabi, [Syllabus::New, Syllabus::Old]);

    let all = x.class_detail(8, None).unwrap();
    assert_eq!(all.subjects.len(), 2);
    let old = x.class_detail(8, Some(Syllabus::Old)).unwrap();
    assert_eq!(old.subjects.len(), 1);
    assert_eq!(old.subjects[0].slug, "mathematics-old");
    assert_eq!(old.subjects[0].chapter_count, 1);
    assert_eq!(old.subjects[0].lesson_count, 3);
    assert_eq!(old.syllabi, [Syllabus::New, Syllabus::Old]);
    assert!(x.class_detail(42, None).is_none());

    let s = x.subject_detail(8, "mathematics-new").unwrap();
    assert_eq!(s.class, 8);
    assert_eq!(s.name, "Mathematics");
    assert_eq!(s.syllabus, Syllabus::New);
    assert_eq!(s.chapters.len(), 2);
    assert_eq!(s.chapters[1].lessons[0].title, "Mid-term Review");
    assert!(x.subject_detail(8, "nope").is_none());
    assert!(x.subject_detail(42, "nope").is_none());

    let id = s.chapters[1].lessons[0].id.clone();
    let ctx = x.lesson_context(&id).unwrap();
    assert_eq!(ctx.class, 8);
    assert_eq!(ctx.subject_slug, "mathematics-new");
    assert_eq!(ctx.chapter_number, 2);
    assert_eq!(ctx.chapter_title, "Sets");
    assert_eq!(ctx.lesson.teacher, "Sita Rai");
    assert!(x.lesson_context("nope").is_none());
    assert_eq!(x.teacher_list().len(), 3);

    let r = x.search_results("reflection", 1);
    assert_eq!(r.query, "reflection");
    assert_eq!(r.total, 2);
    assert_eq!(r.results.len(), 1);

    let st = x.status();
    assert_eq!(st.class_count, 4);
    assert_eq!(st.lesson_count, 8);
    assert_eq!(st.sources.len(), 1);
    assert_eq!(st.skipped.len(), 1);
    assert_eq!(st.warnings.len(), 1);

    let json = serde_json::to_value(&st).unwrap();
    assert!(json.get("scanMillis").is_some());
    let json = serde_json::to_value(&x.classes[0]).unwrap();
    assert!(
        json["subjects"][0]["chapters"][0]["lessons"][0]
            .get("file")
            .is_none()
    );
}

// ------------------------------------------------------------------ report

#[test]
fn renders_reports() {
    let dir = tempfile::tempdir().unwrap();
    let x = dlc_index(dir.path());
    let plain = render(&x, false, &["{class}"]);
    assert!(plain.contains("Warnings (these files are included, but check them):"));
    assert!(
        plain.contains("Skipped (these files will NOT appear in the app):\n  random video.mp4")
    );
    assert!(plain.contains("Expected file names like:\n  {class}"));
    assert!(plain.ends_with("8 lessons in 4 classes, 1 warnings, 1 skipped\n"));
    assert!(!plain.contains("Class 8\n"));

    let verbose = render(&x, true, &[]);
    assert!(verbose.contains("Class 8\n  Mathematics (new syllabus)\n    Chapter 1: Algebra\n      1.1  Basics  [Sita Rai]\n"));

    let empty = render(&Index::default(), false, &[]);
    assert_eq!(empty, "0 lessons in 0 classes, 0 warnings, 0 skipped\n");
}

#[test]
fn check_folder_exit_codes() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), &["T - 1.1 - C - L - S - NEW - 8.mp4"]);
    let ok = check_folder(dir.path(), presets::DLC.pattern, false);
    assert_eq!(ok.exit_code, 0);
    assert!(ok.output.contains("1 lessons in 1 classes"));

    touch(dir.path(), &["bad.mp4"]);
    let bad = check_folder(dir.path(), presets::DLC.pattern, true);
    assert_eq!(bad.exit_code, 1);
    assert!(bad.output.contains("bad.mp4"));
    assert!(bad.output.contains("Class 8"));

    let missing = check_folder(&dir.path().join("nope"), presets::DLC.pattern, false);
    assert_eq!(missing.exit_code, 2);
    assert!(missing.output.contains("does not exist"));

    let broken = check_folder(dir.path(), "match \"{class}", false);
    assert_eq!(broken.exit_code, 2);
    assert!(broken.output.contains("does not compile"));
}
