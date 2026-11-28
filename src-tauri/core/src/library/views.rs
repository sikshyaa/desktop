//! Serializable views of the index, shaped for the frontend.

use serde::Serialize;

use super::{Index, Issue, Lesson, SourceStatus, Teacher};
use crate::catalog::Syllabus;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassSummary {
    pub number: u32,
    pub subject_count: usize,
    pub lesson_count: usize,
    pub syllabi: Vec<Syllabus>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectSummary {
    pub slug: String,
    pub name: String,
    pub syllabus: Syllabus,
    pub chapter_count: usize,
    pub lesson_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassDetail {
    pub number: u32,
    pub syllabi: Vec<Syllabus>,
    pub subjects: Vec<SubjectSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonView {
    pub id: String,
    pub number: String,
    pub title: String,
    pub teacher: String,
}

impl From<&Lesson> for LessonView {
    fn from(l: &Lesson) -> Self {
        LessonView {
            id: l.id.clone(),
            number: l.number.clone(),
            title: l.title.clone(),
            teacher: l.teacher.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterView {
    pub number: u32,
    pub title: String,
    pub lessons: Vec<LessonView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectDetail {
    pub class: u32,
    pub slug: String,
    pub name: String,
    pub syllabus: Syllabus,
    pub chapters: Vec<ChapterView>,
}

/// A lesson with everything needed to show where it belongs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonContext {
    pub class: u32,
    pub subject_slug: String,
    pub subject_name: String,
    pub syllabus: Syllabus,
    pub chapter_number: u32,
    pub chapter_title: String,
    pub lesson: LessonView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResults {
    pub query: String,
    pub total: usize,
    pub results: Vec<LessonContext>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStatus {
    pub scanned_at: u64,
    pub scan_millis: u64,
    pub class_count: usize,
    pub lesson_count: usize,
    pub sources: Vec<SourceStatus>,
    pub skipped: Vec<Issue>,
    pub warnings: Vec<Issue>,
}

impl Index {
    pub fn class_summaries(&self) -> Vec<ClassSummary> {
        self.classes
            .iter()
            .map(|c| ClassSummary {
                number: c.number,
                subject_count: c.subjects.len(),
                lesson_count: c.lesson_count(),
                syllabi: syllabi(c.subjects.iter().map(|s| s.syllabus)),
            })
            .collect()
    }

    /// A class and its subjects, optionally only those of one syllabus.
    pub fn class_detail(&self, number: u32, filter: Option<Syllabus>) -> Option<ClassDetail> {
        let c = self.class(number)?;
        Some(ClassDetail {
            number: c.number,
            syllabi: syllabi(c.subjects.iter().map(|s| s.syllabus)),
            subjects: c
                .subjects
                .iter()
                .filter(|s| filter.is_none_or(|f| s.syllabus == f))
                .map(|s| SubjectSummary {
                    slug: s.slug.clone(),
                    name: s.name.clone(),
                    syllabus: s.syllabus,
                    chapter_count: s.chapters.len(),
                    lesson_count: s.lesson_count(),
                })
                .collect(),
        })
    }

    pub fn subject_detail(&self, class: u32, slug: &str) -> Option<SubjectDetail> {
        let s = self.class(class)?.subject(slug)?;
        Some(SubjectDetail {
            class,
            slug: s.slug.clone(),
            name: s.name.clone(),
            syllabus: s.syllabus,
            chapters: s
                .chapters
                .iter()
                .map(|ch| ChapterView {
                    number: ch.number,
                    title: ch.title.clone(),
                    lessons: ch.lessons.iter().map(LessonView::from).collect(),
                })
                .collect(),
        })
    }

    pub fn lesson_context(&self, id: &str) -> Option<LessonContext> {
        let (class, subject, chapter, lesson) = self.locate(id)?;
        Some(context(class.number, subject, chapter, lesson))
    }

    pub fn teacher_list(&self) -> &[Teacher] {
        &self.teachers
    }

    pub fn search_results(&self, query: &str, limit: usize) -> SearchResults {
        let (hits, total) = self.search(query, limit);
        SearchResults {
            query: query.to_string(),
            total,
            results: hits
                .into_iter()
                .map(|h| context(h.class.number, h.subject, h.chapter, h.lesson))
                .collect(),
        }
    }

    pub fn status(&self) -> LibraryStatus {
        LibraryStatus {
            scanned_at: self.scanned_at,
            scan_millis: self.scan_millis,
            class_count: self.classes.len(),
            lesson_count: self.lesson_count(),
            sources: self.sources.clone(),
            skipped: self.skipped.clone(),
            warnings: self.warnings.clone(),
        }
    }
}

fn context(
    class: u32,
    subject: &super::Subject,
    chapter: &super::Chapter,
    lesson: &Lesson,
) -> LessonContext {
    LessonContext {
        class,
        subject_slug: subject.slug.clone(),
        subject_name: subject.name.clone(),
        syllabus: subject.syllabus,
        chapter_number: chapter.number,
        chapter_title: chapter.title.clone(),
        lesson: lesson.into(),
    }
}

/// Distinct syllabi, new first.
fn syllabi(items: impl Iterator<Item = Syllabus>) -> Vec<Syllabus> {
    let mut v: Vec<Syllabus> = items.collect();
    v.sort_by(|a, b| b.cmp(a));
    v.dedup();
    v
}
