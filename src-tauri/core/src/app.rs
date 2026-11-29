//! The application façade: sources and watch progress persisted in
//! SurrealDB, and the library index rebuilt from the sources.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use serde::Serialize;
use surrealdb::{
    Surreal,
    engine::local::{Db, Mem, SurrealKv},
    types::{RecordId, RecordIdKey, SurrealValue},
};

use crate::catalog::{Entry, Syllabus};
use crate::error::SikshyaaError;
use crate::library::views::{
    ClassDetail, ClassSummary, LessonContext, LibraryStatus, SearchResults, SubjectDetail,
};
use crate::library::{self, Index, Issue, ScanSource, Teacher};
use crate::media::{self, MediaResponse};
use crate::models::source::{self, NewSource, Source, SourceRecord};
use crate::pattern::presets::{self, Preset};
use crate::pattern::{Pattern, PatternError, Rejection};
use crate::progress::{self, LessonProgress, ProgressUpdate};

const PROGRESS_TABLENAME: &str = "progress";

pub struct SikshyaaApp {
    db: Surreal<Db>,
    index: RwLock<Arc<Index>>,
    progress_limit: usize,
}

/// What a pattern reads, for the editor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternInfo {
    pub extensions: Vec<String>,
    pub templates: Vec<String>,
}

/// The result of running a pattern on one file name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileNameTest {
    pub entry: Option<Entry>,
    /// Why the name was not read, when it was not.
    pub message: Option<String>,
}

/// One lesson found by a preview scan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRow {
    pub path: String,
    pub class: u32,
    pub subject: String,
    pub syllabus: Syllabus,
    pub chapter: u32,
    pub chapter_title: String,
    pub lesson: String,
    pub lesson_title: String,
    pub teacher: String,
}

/// What a source would contain, without saving it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub lesson_count: usize,
    pub class_count: usize,
    pub lessons: Vec<PreviewRow>,
    pub skipped: Vec<Issue>,
    pub warnings: Vec<Issue>,
}

#[derive(Debug, Clone, SurrealValue)]
struct ProgressRecord {
    id: Option<RecordId>,
    position: f64,
    duration: f64,
    completed: bool,
    updated_at: i64,
    title: String,
    subtitle: String,
    href: String,
}

impl ProgressRecord {
    fn from_progress(p: &LessonProgress) -> Self {
        ProgressRecord {
            id: Some(RecordId::new(PROGRESS_TABLENAME, p.lesson_id.as_str())),
            position: p.position,
            duration: p.duration,
            completed: p.completed,
            updated_at: p.updated_at as i64,
            title: p.title.clone(),
            subtitle: p.subtitle.clone(),
            href: p.href.clone(),
        }
    }

    fn into_progress(self) -> LessonProgress {
        LessonProgress {
            lesson_id: self
                .id
                .map(|id| source::key_string(&id.key))
                .unwrap_or_default(),
            position: self.position,
            duration: self.duration,
            completed: self.completed,
            updated_at: self.updated_at.max(0) as u64,
            title: self.title,
            subtitle: self.subtitle,
            href: self.href,
        }
    }
}

impl SikshyaaApp {
    pub async fn with_file_surreal(path: impl AsRef<Path>) -> Result<Self, SikshyaaError> {
        let db = Surreal::new::<SurrealKv>(path.as_ref()).await?;
        Self::init(db).await
    }

    pub async fn with_memory_surreal() -> Result<Self, SikshyaaError> {
        let db = Surreal::new::<Mem>(()).await?;
        Self::init(db).await
    }

    async fn init(db: Surreal<Db>) -> Result<Self, SikshyaaError> {
        db.use_ns("sikshyaa").use_db("main").await?;
        db.query(
            "DEFINE TABLE IF NOT EXISTS source SCHEMALESS; \
             DEFINE TABLE IF NOT EXISTS progress SCHEMALESS;",
        )
        .await?
        .check()?;
        Ok(Self {
            db,
            index: RwLock::new(Arc::new(Index::default())),
            progress_limit: progress::MAX_ENTRIES,
        })
    }

    /// Changes how many lessons' progress is kept (default
    /// [`progress::MAX_ENTRIES`]).
    pub fn with_progress_limit(mut self, limit: usize) -> Self {
        self.progress_limit = limit.max(1);
        self
    }

    // ------------------------------------------------------------ sources

    /// Checks a source before saving it, returning it with a trimmed name.
    pub fn validate_source(source: NewSource) -> Result<NewSource, SikshyaaError> {
        let name = source.name.trim().to_string();
        if name.is_empty() {
            return Err(SikshyaaError::MissingName);
        }
        if !Path::new(&source.path).is_dir() {
            tracing::error!(path = %source.path, "source folder does not exist");
            return Err(SikshyaaError::InvalidVideoDirectory);
        }
        Pattern::compile(&source.pattern)?;
        Ok(NewSource { name, ..source })
    }

    pub async fn create_source(&self, source: NewSource) -> Result<Source, SikshyaaError> {
        let source = Self::validate_source(source)?;
        tracing::debug!(name = %source.name, path = %source.path, "creating source");
        let id = RecordId::new(source::SOURCE_TABLENAME, RecordIdKey::ulid());
        let mut record = SourceRecord::from_new(source);
        record.id = Some(id.clone());
        let created: Option<SourceRecord> = self.db.create(id).content(record).await?;
        let created = created.ok_or(SikshyaaError::SourceNotSaved)?.into_source();
        tracing::info!(id = %created.id, "source created");
        self.rescan().await?;
        Ok(created)
    }

    pub async fn edit_source(&self, id: &str, source: NewSource) -> Result<Source, SikshyaaError> {
        let source = Self::validate_source(source)?;
        self.get_source(id).await?;
        let mut record = SourceRecord::from_new(source);
        record.id = Some(source::record_id(id));
        let updated: Option<SourceRecord> = self
            .db
            .update(source::record_id(id))
            .content(record)
            .await?;
        let updated = updated.ok_or(SikshyaaError::SourceNotSaved)?.into_source();
        self.rescan().await?;
        Ok(updated)
    }

    pub async fn delete_source(&self, id: &str) -> Result<(), SikshyaaError> {
        let deleted: Option<SourceRecord> = self.db.delete(source::record_id(id)).await?;
        deleted.ok_or(SikshyaaError::SourceNotFound)?;
        self.rescan().await?;
        Ok(())
    }

    /// Every source, oldest first.
    pub async fn list_sources(&self) -> Result<Vec<Source>, SikshyaaError> {
        let mut result = self
            .db
            .query("SELECT * FROM type::table($table) ORDER BY id ASC")
            .bind(("table", source::SOURCE_TABLENAME))
            .await?;
        let records: Vec<SourceRecord> = result.take(0)?;
        Ok(records.into_iter().map(SourceRecord::into_source).collect())
    }

    pub async fn get_source(&self, id: &str) -> Result<Source, SikshyaaError> {
        let record: Option<SourceRecord> = self.db.select(source::record_id(id)).await?;
        Ok(record.ok_or(SikshyaaError::SourceNotFound)?.into_source())
    }

    /// On first run, adds `folder` as a source read with the DLC preset.
    /// Does nothing when sources exist or the folder is missing.
    pub async fn seed_default_source(
        &self,
        folder: &Path,
    ) -> Result<Option<Source>, SikshyaaError> {
        if !self.list_sources().await?.is_empty() || !folder.is_dir() {
            return Ok(None);
        }
        tracing::info!(path = ?folder, "seeding the default DLC source");
        let source = NewSource::new("DLC", folder.display().to_string(), presets::DLC.pattern);
        Ok(Some(self.create_source(source).await?))
    }

    // ------------------------------------------------------------ patterns

    pub fn presets() -> &'static [Preset] {
        &presets::ALL
    }

    pub fn check_pattern(pattern: &str) -> Result<PatternInfo, PatternError> {
        let p = Pattern::compile(pattern)?;
        Ok(PatternInfo {
            extensions: p.extensions().to_vec(),
            templates: p.templates().into_iter().map(String::from).collect(),
        })
    }

    pub fn test_file_name(pattern: &str, file_name: &str) -> Result<FileNameTest, PatternError> {
        let p = Pattern::compile(pattern)?;
        Ok(match p.parse(file_name) {
            Ok(entry) => FileNameTest {
                entry: Some(entry),
                message: None,
            },
            Err(Rejection::NotVideo) => FileNameTest {
                entry: None,
                message: Some(format!(
                    "the pattern only reads files ending in: {}",
                    p.extensions().join(", ")
                )),
            },
            Err(Rejection::Skipped(m)) => FileNameTest {
                entry: None,
                message: Some(m),
            },
        })
    }

    /// Scans a folder with a pattern without saving anything, so a pattern
    /// can be tried against real files. At most `limit` lessons are listed.
    pub fn preview_source(
        path: &str,
        pattern: &str,
        limit: usize,
    ) -> Result<Preview, SikshyaaError> {
        Pattern::compile(pattern)?;
        if !Path::new(path).is_dir() {
            return Err(SikshyaaError::InvalidVideoDirectory);
        }
        let index = library::build(&[ScanSource {
            id: "preview".into(),
            name: "preview".into(),
            path: PathBuf::from(path),
            pattern: pattern.into(),
        }]);
        let mut lessons = Vec::new();
        for c in &index.classes {
            for s in &c.subjects {
                for ch in &s.chapters {
                    for l in &ch.lessons {
                        lessons.push(PreviewRow {
                            path: l.path.clone(),
                            class: c.number,
                            subject: s.name.clone(),
                            syllabus: s.syllabus,
                            chapter: ch.number,
                            chapter_title: ch.title.clone(),
                            lesson: l.number.clone(),
                            lesson_title: l.title.clone(),
                            teacher: l.teacher.clone(),
                        });
                    }
                }
            }
        }
        lessons.truncate(limit);
        Ok(Preview {
            lesson_count: index.lesson_count(),
            class_count: index.classes.len(),
            lessons,
            skipped: index.skipped,
            warnings: index.warnings,
        })
    }

    // ------------------------------------------------------------ library

    /// Rebuilds the library from every source and swaps it in.
    pub async fn rescan(&self) -> Result<LibraryStatus, SikshyaaError> {
        let sources: Vec<ScanSource> = self
            .list_sources()
            .await?
            .into_iter()
            .map(|s| ScanSource {
                id: s.id,
                name: s.name,
                path: PathBuf::from(s.path),
                pattern: s.pattern,
            })
            .collect();
        let index = Arc::new(library::build(&sources));
        tracing::info!(
            lessons = index.lesson_count(),
            skipped = index.skipped.len(),
            millis = index.scan_millis,
            "library scanned"
        );
        let status = index.status();
        *self.index.write().unwrap_or_else(|e| e.into_inner()) = index;
        Ok(status)
    }

    /// The current library snapshot.
    pub fn index(&self) -> Arc<Index> {
        self.index.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn library_status(&self) -> LibraryStatus {
        self.index().status()
    }

    pub fn classes(&self) -> Vec<ClassSummary> {
        self.index().class_summaries()
    }

    /// A class, optionally filtered to `"old"` or `"new"` syllabus. An
    /// unknown syllabus filter shows every subject.
    pub fn class(&self, number: u32, syllabus: Option<&str>) -> Option<ClassDetail> {
        self.index()
            .class_detail(number, syllabus.and_then(Syllabus::from_param))
    }

    pub fn subject(&self, class: u32, slug: &str) -> Option<SubjectDetail> {
        self.index().subject_detail(class, slug)
    }

    pub fn lesson(&self, id: &str) -> Option<LessonContext> {
        self.index().lesson_context(id)
    }

    pub fn teachers(&self) -> Vec<Teacher> {
        self.index().teacher_list().to_vec()
    }

    pub fn search(&self, query: &str, limit: usize) -> SearchResults {
        self.index().search_results(query, limit)
    }

    /// Serves a lesson's video (with HTTP range support).
    pub fn serve_media(&self, lesson_id: &str, range: Option<&str>) -> MediaResponse {
        let index = self.index();
        media::serve(index.lesson_file(lesson_id), range)
    }

    // ------------------------------------------------------------ progress

    pub async fn record_progress(
        &self,
        lesson_id: &str,
        update: ProgressUpdate,
    ) -> Result<LessonProgress, SikshyaaError> {
        self.save_progress(lesson_id, &update, library::now_millis(), false)
            .await
    }

    /// Marks a lesson as watched (e.g. when the video ends).
    pub async fn complete_lesson(
        &self,
        lesson_id: &str,
        update: ProgressUpdate,
    ) -> Result<LessonProgress, SikshyaaError> {
        self.save_progress(lesson_id, &update, library::now_millis(), true)
            .await
    }

    /// Records progress at a given time (milliseconds since the epoch).
    pub async fn save_progress(
        &self,
        lesson_id: &str,
        update: &ProgressUpdate,
        now: u64,
        mark_complete: bool,
    ) -> Result<LessonProgress, SikshyaaError> {
        if self.index().locate(lesson_id).is_none() {
            return Err(SikshyaaError::LessonNotFound);
        }
        let previous = self.get_progress(lesson_id).await?;
        let next = progress::apply(previous.as_ref(), lesson_id, update, now, mark_complete)
            .ok_or(SikshyaaError::ProgressNotSaved)?;
        let saved: Option<ProgressRecord> = self
            .db
            .upsert(RecordId::new(PROGRESS_TABLENAME, lesson_id))
            .content(ProgressRecord::from_progress(&next))
            .await?;
        let saved = saved.ok_or(SikshyaaError::ProgressNotSaved)?;
        self.prune_progress().await?;
        Ok(saved.into_progress())
    }

    async fn prune_progress(&self) -> Result<(), SikshyaaError> {
        let all = self.all_progress().await?;
        for p in all.into_iter().skip(self.progress_limit) {
            self.clear_progress(&p.lesson_id).await?;
        }
        Ok(())
    }

    pub async fn get_progress(
        &self,
        lesson_id: &str,
    ) -> Result<Option<LessonProgress>, SikshyaaError> {
        let record: Option<ProgressRecord> = self
            .db
            .select(RecordId::new(PROGRESS_TABLENAME, lesson_id))
            .await?;
        Ok(record.map(ProgressRecord::into_progress))
    }

    /// Every saved progress entry, most recent first.
    pub async fn all_progress(&self) -> Result<Vec<LessonProgress>, SikshyaaError> {
        let mut result = self
            .db
            .query("SELECT * FROM type::table($table) ORDER BY updated_at DESC")
            .bind(("table", PROGRESS_TABLENAME))
            .await?;
        let records: Vec<ProgressRecord> = result.take(0)?;
        Ok(records
            .into_iter()
            .map(ProgressRecord::into_progress)
            .collect())
    }

    /// Progress keyed by lesson id, for marking lessons as watched.
    pub async fn progress_map(&self) -> Result<HashMap<String, LessonProgress>, SikshyaaError> {
        Ok(self
            .all_progress()
            .await?
            .into_iter()
            .map(|p| (p.lesson_id.clone(), p))
            .collect())
    }

    /// Lessons started but not finished, most recent first.
    pub async fn continue_watching(
        &self,
        limit: usize,
    ) -> Result<Vec<LessonProgress>, SikshyaaError> {
        Ok(progress::continue_watching(
            self.all_progress().await?,
            limit,
        ))
    }

    pub async fn clear_progress(&self, lesson_id: &str) -> Result<(), SikshyaaError> {
        let _: Option<ProgressRecord> = self
            .db
            .delete(RecordId::new(PROGRESS_TABLENAME, lesson_id))
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
