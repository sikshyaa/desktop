//! Scans source folders with their patterns and builds an immutable,
//! in-memory catalogue of classes, subjects, chapters and lessons.
//!
//! The folders are the source of truth: nothing about videos is stored, so
//! the catalogue can never go stale. A scan produces a fresh [`Index`].

pub mod report;
mod search;
pub mod views;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::catalog::{self, Entry, Syllabus};
use crate::pattern::{Pattern, Rejection};

pub use search::SearchHit;

/// One folder to scan and the pattern that reads it.
#[derive(Debug, Clone)]
pub struct ScanSource {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    pub pattern: String,
}

/// What happened to a source during the scan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceStatus {
    pub id: String,
    pub name: String,
    pub path: String,
    /// False when the folder is missing (e.g. a USB drive is not plugged in).
    pub exists: bool,
    pub lesson_count: usize,
    /// Set when the folder could not be read or the pattern does not compile.
    pub error: Option<String>,
}

/// A message about one file, relative to its source folder.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    pub source: String,
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lesson {
    /// Stable hash of the file's absolute path.
    pub id: String,
    pub number: String,
    pub title: String,
    pub teacher: String,
    /// Slash separated, relative to the source folder.
    pub path: String,
    pub source_id: String,
    #[serde(skip)]
    pub file: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
pub struct Chapter {
    pub number: u32,
    pub title: String,
    pub lessons: Vec<Lesson>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Subject {
    /// Unique within its class and stable across scans.
    pub slug: String,
    pub name: String,
    pub syllabus: Syllabus,
    pub class: u32,
    pub chapters: Vec<Chapter>,
}

impl Subject {
    pub fn lesson_count(&self) -> usize {
        self.chapters.iter().map(|c| c.lessons.len()).sum()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Class {
    pub number: u32,
    pub subjects: Vec<Subject>,
}

impl Class {
    pub fn subject(&self, slug: &str) -> Option<&Subject> {
        self.subjects.iter().find(|s| s.slug == slug)
    }

    pub fn lesson_count(&self) -> usize {
        self.subjects.iter().map(Subject::lesson_count).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Teacher {
    pub name: String,
    pub lesson_count: usize,
    /// Distinct subject names, sorted.
    pub subjects: Vec<String>,
}

/// Where a lesson lives in the tree: class, subject, chapter, lesson indexes.
type Location = (usize, usize, usize, usize);

/// A read-only snapshot of the library.
#[derive(Debug, Clone, Default)]
pub struct Index {
    /// Milliseconds since the Unix epoch.
    pub scanned_at: u64,
    pub scan_millis: u64,
    pub sources: Vec<SourceStatus>,
    pub classes: Vec<Class>,
    pub teachers: Vec<Teacher>,
    /// Video files that could not be read as lessons.
    pub skipped: Vec<Issue>,
    /// Lessons that are included but probably named by mistake.
    pub warnings: Vec<Issue>,
    locations: HashMap<String, Location>,
    search: Vec<search::SearchDoc>,
}

impl Index {
    pub fn class(&self, number: u32) -> Option<&Class> {
        self.classes.iter().find(|c| c.number == number)
    }

    pub fn lesson_count(&self) -> usize {
        self.locations.len()
    }

    /// The lesson with this id and the class, subject and chapter holding it.
    pub fn locate(&self, id: &str) -> Option<(&Class, &Subject, &Chapter, &Lesson)> {
        let &(c, s, ch, l) = self.locations.get(id)?;
        let class = &self.classes[c];
        let subject = &class.subjects[s];
        let chapter = &subject.chapters[ch];
        Some((class, subject, chapter, &chapter.lessons[l]))
    }

    /// The video file for a lesson id. Only files found by a scan are ever
    /// returned, so ids cannot be used to read arbitrary files.
    pub fn lesson_file(&self, id: &str) -> Option<&Path> {
        self.locate(id).map(|(.., l)| l.file.as_path())
    }
}

/// Lesson metadata read from one file, before grouping.
struct Found {
    source_id: String,
    path: String,
    file: PathBuf,
    entry: Entry,
}

/// Scans every source and builds the catalogue.
pub fn build(sources: &[ScanSource]) -> Index {
    let start = Instant::now();
    let mut index = Index {
        scanned_at: now_millis(),
        ..Index::default()
    };
    let mut found = Vec::new();
    let mut seen_ids: HashMap<String, String> = HashMap::new();

    for src in sources {
        let mut status = SourceStatus {
            id: src.id.clone(),
            name: src.name.clone(),
            path: src.path.display().to_string(),
            exists: src.path.exists(),
            lesson_count: 0,
            error: None,
        };
        let pattern = match Pattern::compile(&src.pattern) {
            Ok(p) => p,
            Err(e) => {
                status.error = Some(format!("pattern does not compile: {e}"));
                index.sources.push(status);
                continue;
            }
        };
        if status.exists && !src.path.is_dir() {
            status.error = Some("not a folder".into());
        } else if status.exists {
            let before = found.len();
            scan_folder(src, &pattern, &mut index, &mut found, &mut seen_ids);
            status.lesson_count = found.len() - before;
        }
        index.sources.push(status);
    }

    group(&mut index, found);
    index.skipped.sort();
    index.warnings.sort();
    index.search = search::build_docs(&index.classes);
    index.scan_millis = start.elapsed().as_millis() as u64;
    index
}

fn scan_folder(
    src: &ScanSource,
    pattern: &Pattern,
    index: &mut Index,
    found: &mut Vec<Found>,
    seen_ids: &mut HashMap<String, String>,
) {
    let relative = |p: &Path| -> String {
        p.strip_prefix(&src.path)
            .unwrap_or(p)
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/")
    };
    for item in walkdir::WalkDir::new(&src.path).sort_by_file_name() {
        let item = match item {
            Ok(item) => item,
            Err(err) => {
                index.skipped.push(Issue {
                    source: src.name.clone(),
                    path: err.path().map(relative).unwrap_or_default(),
                    message: format!("could not read: {err}"),
                });
                continue;
            }
        };
        if !item.file_type().is_file() {
            continue;
        }
        let name = item.file_name().to_string_lossy();
        // macOS writes these metadata files next to every video copied onto
        // a FAT/exFAT USB drive. They are not videos.
        if name.starts_with("._") {
            continue;
        }
        let path = relative(item.path());
        let entry = match pattern.parse(&name) {
            Ok(e) => e,
            Err(Rejection::NotVideo) => continue,
            Err(Rejection::Skipped(message)) => {
                index.skipped.push(Issue {
                    source: src.name.clone(),
                    path,
                    message,
                });
                continue;
            }
        };
        let file = item.path().to_path_buf();
        let id = lesson_id(&file);
        if let Some(other) = seen_ids.get(&id) {
            index.warnings.push(Issue {
                source: src.name.clone(),
                path,
                message: format!("already listed by source \"{other}\"; shown once"),
            });
            continue;
        }
        seen_ids.insert(id, src.name.clone());
        for w in &entry.warnings {
            index.warnings.push(Issue {
                source: src.name.clone(),
                path: path.clone(),
                message: w.clone(),
            });
        }
        found.push(Found {
            source_id: src.id.clone(),
            path,
            file,
            entry,
        });
    }
}

type ChapterMap = BTreeMap<(u32, String), Vec<Lesson>>;
type SubjectMap = BTreeMap<(String, Reverse<Syllabus>), ChapterMap>;
/// Class, subject, syllabus, chapter, chapter title, lesson, title, teacher.
type LessonKey = (u32, String, Syllabus, u32, String, String, String, String);

/// Groups found lessons into the sorted class tree and teacher list.
fn group(index: &mut Index, found: Vec<Found>) {
    let mut tree: BTreeMap<u32, SubjectMap> = BTreeMap::new();
    let mut teachers: BTreeMap<String, (usize, BTreeSet<String>)> = BTreeMap::new();
    let mut duplicates: HashMap<LessonKey, String> = HashMap::new();

    for f in found {
        let e = f.entry;
        let key = (
            e.class,
            e.subject.clone(),
            e.syllabus,
            e.chapter,
            e.chapter_title.clone(),
            e.lesson.clone(),
            e.lesson_title.clone(),
            e.teacher.clone(),
        );
        if let Some(other) = duplicates.get(&key) {
            let source = index
                .sources
                .iter()
                .find(|s| s.id == f.source_id)
                .map(|s| s.name.clone())
                .unwrap_or_default();
            index.warnings.push(Issue {
                source,
                path: f.path.clone(),
                message: format!("same lesson as {other}"),
            });
        } else {
            duplicates.insert(key, f.path.clone());
        }

        let t = teachers.entry(e.teacher.clone()).or_default();
        t.0 += 1;
        t.1.insert(e.subject.clone());

        tree.entry(e.class)
            .or_default()
            .entry((e.subject, Reverse(e.syllabus)))
            .or_default()
            .entry((e.chapter, e.chapter_title))
            .or_default()
            .push(Lesson {
                id: lesson_id(&f.file),
                number: e.lesson,
                title: e.lesson_title,
                teacher: e.teacher,
                path: f.path,
                source_id: f.source_id,
                file: f.file,
            });
    }

    for (number, subjects) in tree {
        let ci = index.classes.len();
        let mut used = BTreeSet::new();
        let mut class = Class {
            number,
            subjects: Vec::new(),
        };
        for ((name, Reverse(syllabus)), chapters) in subjects {
            let si = class.subjects.len();
            let slug = unique_slug(
                format!("{}-{}", slugify(&name), syllabus.as_str()),
                &mut used,
            );
            let mut subject = Subject {
                slug,
                name,
                syllabus,
                class: number,
                chapters: Vec::new(),
            };
            for ((chapter_number, title), mut lessons) in chapters {
                let chi = subject.chapters.len();
                lessons.sort_by(|a, b| {
                    catalog::compare_lesson_numbers(&a.number, &b.number)
                        .then_with(|| a.title.cmp(&b.title))
                        .then_with(|| a.path.cmp(&b.path))
                });
                for (li, l) in lessons.iter().enumerate() {
                    index.locations.insert(l.id.clone(), (ci, si, chi, li));
                }
                subject.chapters.push(Chapter {
                    number: chapter_number,
                    title,
                    lessons,
                });
            }
            class.subjects.push(subject);
        }
        index.classes.push(class);
    }

    index.teachers = teachers
        .into_iter()
        .map(|(name, (lesson_count, subjects))| Teacher {
            name,
            lesson_count,
            subjects: subjects.into_iter().collect(),
        })
        .collect();
}

/// A short, stable, URL-safe id derived from a file's absolute path, so
/// links and watch progress survive rescans and restarts.
pub fn lesson_id(file: &Path) -> String {
    let normalized = file.to_string_lossy().replace('\\', "/");
    let digest = Sha256::digest(normalized.as_bytes());
    digest[..8].iter().map(|b| format!("{b:02x}")).collect()
}

/// Lower-cases `s` and joins runs of letters, marks and digits with `-`.
/// Non-Latin scripts (e.g. Devanagari) are kept as they are.
pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in s.to_lowercase().chars() {
        if c.is_alphanumeric() || is_mark(c) {
            if dash && !out.is_empty() {
                out.push('-');
            }
            out.push(c);
            dash = false;
        } else {
            dash = true;
        }
    }
    if out.is_empty() {
        "subject".into()
    } else {
        out
    }
}

/// Combining marks used by Indic scripts (vowel signs, viramas, ...), which
/// `char::is_alphanumeric` does not count as letters.
pub(crate) fn is_mark(c: char) -> bool {
    matches!(c as u32,
        0x0300..=0x036F | 0x0900..=0x0903 | 0x093A..=0x094F | 0x0951..=0x0957 | 0x0962..=0x0963
        | 0x0981..=0x0983 | 0x09BC..=0x09D7 | 0x0A01..=0x0A03 | 0x0A3C..=0x0A51 | 0x0B01..=0x0B03
        | 0x0B3C..=0x0B57 | 0x0C00..=0x0C04 | 0x0C3C..=0x0C56 | 0x0D00..=0x0D03 | 0x0D3B..=0x0D57
        | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)
}

fn unique_slug(base: String, used: &mut BTreeSet<String>) -> String {
    let mut slug = base.clone();
    let mut i = 2;
    while used.contains(&slug) {
        slug = format!("{base}-{i}");
        i += 1;
    }
    used.insert(slug.clone());
    slug
}

pub(crate) fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

#[cfg(test)]
pub(crate) mod tests;
