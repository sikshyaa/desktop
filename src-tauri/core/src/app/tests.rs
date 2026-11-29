use super::*;
use crate::library::tests::touch;

const DLC_FILES: &[&str] = &[
    "T - 1.1 - Light - Reflection - Science - NEW - 8.mp4",
    "T - 1.2 - Light - Refraction - Science - NEW - 8.mp4",
    "U - 2.1 - Sets - Intro - Maths - OLD - 9.mp4",
    "broken.mp4",
];

async fn app() -> SikshyaaApp {
    SikshyaaApp::with_memory_surreal().await.unwrap()
}

fn dlc_source(name: &str, dir: &Path) -> NewSource {
    NewSource::new(name, dir.display().to_string(), presets::DLC.pattern)
}

fn library_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), DLC_FILES);
    dir
}

fn update(position: f64, duration: f64) -> ProgressUpdate {
    ProgressUpdate {
        position,
        duration,
        title: "Reflection".into(),
        subtitle: "Class 8 · Science".into(),
        href: "/class/8/subject/science-new".into(),
    }
}

// ------------------------------------------------------------------ sources

#[tokio::test]
async fn file_backed_database_stores_sources() {
    // SurrealKV keeps its file lock until background tasks finish, so the
    // database is not reopened here.
    let db_dir = tempfile::tempdir().unwrap();
    let lib = library_dir();
    let app = SikshyaaApp::with_file_surreal(db_dir.path().join("sikshyaa.db"))
        .await
        .unwrap();
    app.create_source(dlc_source("DLC", lib.path()))
        .await
        .unwrap();
    assert_eq!(app.list_sources().await.unwrap().len(), 1);
}

#[tokio::test]
async fn create_source_validates_and_rescans() {
    let app = app().await;
    let lib = library_dir();
    let created = app
        .create_source(dlc_source("  DLC  ", lib.path()))
        .await
        .unwrap();
    assert!(!created.id.is_empty());
    assert_eq!(created.name, "DLC");
    assert_eq!(created.path, lib.path().display().to_string());
    assert_eq!(created.pattern, presets::DLC.pattern);
    // Creating a source rebuilt the library.
    assert_eq!(app.library_status().lesson_count, 3);
    assert_eq!(app.library_status().skipped.len(), 1);
}

#[tokio::test]
async fn create_source_rejects_bad_input() {
    let app = app().await;
    let lib = library_dir();
    let err = app
        .create_source(dlc_source(" ", lib.path()))
        .await
        .unwrap_err();
    assert!(matches!(err, SikshyaaError::MissingName));
    let err = app
        .create_source(dlc_source("x", &lib.path().join("missing")))
        .await
        .unwrap_err();
    assert!(matches!(err, SikshyaaError::InvalidVideoDirectory));
    let err = app
        .create_source(NewSource::new(
            "x",
            lib.path().display().to_string(),
            "match \"{class}\"",
        ))
        .await
        .unwrap_err();
    match err {
        SikshyaaError::InvalidPattern(e) => assert!(e.message.contains("`subject` is required")),
        other => panic!("unexpected {other:?}"),
    }
    assert!(app.list_sources().await.unwrap().is_empty());
}

#[tokio::test]
async fn list_get_edit_and_delete_sources() {
    let app = app().await;
    let lib = library_dir();
    let other = tempfile::tempdir().unwrap();
    let a = app
        .create_source(dlc_source("A", lib.path()))
        .await
        .unwrap();
    let b = app
        .create_source(NewSource::new(
            "B",
            other.path().display().to_string(),
            presets::SIMPLE.pattern,
        ))
        .await
        .unwrap();

    let all = app.list_sources().await.unwrap();
    let names: Vec<&str> = all.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["A", "B"]);
    assert_eq!(app.get_source(&a.id).await.unwrap(), a);

    let edited = app
        .edit_source(
            &b.id,
            NewSource::new(
                "B2",
                lib.path().display().to_string(),
                presets::SIMPLE.pattern,
            ),
        )
        .await
        .unwrap();
    assert_eq!(edited.id, b.id);
    assert_eq!(edited.name, "B2");
    assert_eq!(
        app.get_source(&b.id).await.unwrap().path,
        lib.path().display().to_string()
    );

    let err = app
        .edit_source(
            &b.id,
            NewSource::new(
                "B3",
                "/path/that/does/not/exist/9999",
                presets::SIMPLE.pattern,
            ),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, SikshyaaError::InvalidVideoDirectory));
    let err = app
        .edit_source("missing", dlc_source("X", lib.path()))
        .await
        .unwrap_err();
    assert!(matches!(err, SikshyaaError::SourceNotFound));

    app.delete_source(&a.id).await.unwrap();
    assert!(matches!(
        app.get_source(&a.id).await.unwrap_err(),
        SikshyaaError::SourceNotFound
    ));
    assert!(matches!(
        app.delete_source(&a.id).await.unwrap_err(),
        SikshyaaError::SourceNotFound
    ));
    // The SIMPLE pattern reads none of the DLC files.
    assert_eq!(app.library_status().lesson_count, 0);
}

#[tokio::test]
async fn seeds_the_default_source_once() {
    let app = app().await;
    let lib = library_dir();
    assert!(
        app.seed_default_source(&lib.path().join("missing"))
            .await
            .unwrap()
            .is_none()
    );
    let seeded = app.seed_default_source(lib.path()).await.unwrap().unwrap();
    assert_eq!(seeded.name, "DLC");
    assert_eq!(seeded.pattern, presets::DLC.pattern);
    assert!(app.seed_default_source(lib.path()).await.unwrap().is_none());
    assert_eq!(app.list_sources().await.unwrap().len(), 1);
}

// ----------------------------------------------------------------- patterns

#[test]
fn pattern_tools() {
    assert_eq!(SikshyaaApp::presets().len(), 2);

    let info = SikshyaaApp::check_pattern(presets::SIMPLE.pattern).unwrap();
    assert_eq!(info.extensions, ["mp4", "m4v", "webm"]);
    assert_eq!(
        info.templates,
        ["Class {class} - {subject} - {lesson} - {lesson_title}"]
    );
    assert!(SikshyaaApp::check_pattern("nope").is_err());

    let ok = SikshyaaApp::test_file_name(presets::DLC.pattern, "T - 1.1 - C - L - S - OLD - 8.mp4")
        .unwrap();
    assert_eq!(ok.entry.unwrap().class, 8);
    assert_eq!(ok.message, None);
    let skipped = SikshyaaApp::test_file_name(presets::DLC.pattern, "random.mp4").unwrap();
    assert!(skipped.entry.is_none());
    assert!(skipped.message.unwrap().contains("does not match"));
    let wrong_ext = SikshyaaApp::test_file_name(presets::DLC.pattern, "a.mkv").unwrap();
    assert_eq!(
        wrong_ext.message.as_deref(),
        Some("the pattern only reads files ending in: mp4")
    );
    assert!(SikshyaaApp::test_file_name("nope", "a.mp4").is_err());
}

#[test]
fn preview_scans_without_saving() {
    let lib = library_dir();
    let path = lib.path().display().to_string();
    let p = SikshyaaApp::preview_source(&path, presets::DLC.pattern, 2).unwrap();
    assert_eq!(p.lesson_count, 3);
    assert_eq!(p.class_count, 2);
    assert_eq!(p.lessons.len(), 2);
    assert_eq!(p.lessons[0].lesson_title, "Reflection");
    assert_eq!(p.lessons[0].chapter_title, "Light");
    assert_eq!(p.lessons[0].teacher, "T");
    assert_eq!(p.lessons[0].syllabus, Syllabus::New);
    assert_eq!(p.skipped.len(), 1);
    assert!(p.warnings.is_empty());

    assert!(matches!(
        SikshyaaApp::preview_source(&path, "bad", 10).unwrap_err(),
        SikshyaaError::InvalidPattern(_)
    ));
    assert!(matches!(
        SikshyaaApp::preview_source("/path/that/does/not/exist/9999", presets::DLC.pattern, 10)
            .unwrap_err(),
        SikshyaaError::InvalidVideoDirectory
    ));
}

// ------------------------------------------------------------------ library

#[tokio::test]
async fn library_queries() {
    let app = app().await;
    let lib = library_dir();
    app.create_source(dlc_source("DLC", lib.path()))
        .await
        .unwrap();

    let classes = app.classes();
    assert_eq!(classes.iter().map(|c| c.number).collect::<Vec<_>>(), [8, 9]);
    assert_eq!(app.class(8, None).unwrap().subjects.len(), 1);
    assert_eq!(app.class(9, Some("old")).unwrap().subjects.len(), 1);
    assert_eq!(app.class(9, Some("new")).unwrap().subjects.len(), 0);
    assert_eq!(app.class(9, Some("bogus")).unwrap().subjects.len(), 1);
    assert!(app.class(1, None).is_none());

    let subject = app.subject(8, "science-new").unwrap();
    assert_eq!(subject.chapters[0].lessons.len(), 2);
    assert!(app.subject(8, "nope").is_none());

    let id = subject.chapters[0].lessons[0].id.clone();
    assert_eq!(app.lesson(&id).unwrap().lesson.title, "Reflection");
    assert!(app.lesson("nope").is_none());

    assert_eq!(app.teachers().len(), 2);
    assert_eq!(app.search("refraction", 10).total, 1);
    assert_eq!(app.index().lesson_count(), 3);

    let media = app.serve_media(&id, Some("bytes=0-1"));
    assert_eq!(media.status, 206);
    assert_eq!(media.body, b"vi");
    assert_eq!(app.serve_media("nope", None).status, 404);

    // New files show up after a rescan.
    touch(
        lib.path(),
        &["T - 1.3 - Light - Lenses - Science - NEW - 8.mp4"],
    );
    assert_eq!(app.library_status().lesson_count, 3);
    let status = app.rescan().await.unwrap();
    assert_eq!(status.lesson_count, 4);
}

// ----------------------------------------------------------------- progress

async fn app_with_lessons() -> (SikshyaaApp, tempfile::TempDir, Vec<String>) {
    let app = app().await;
    let lib = library_dir();
    app.create_source(dlc_source("DLC", lib.path()))
        .await
        .unwrap();
    let ids = app
        .index()
        .classes
        .iter()
        .flat_map(|c| &c.subjects)
        .flat_map(|s| &s.chapters)
        .flat_map(|ch| &ch.lessons)
        .map(|l| l.id.clone())
        .collect();
    (app, lib, ids)
}

#[tokio::test]
async fn records_and_reads_progress() {
    let (app, _lib, ids) = app_with_lessons().await;
    let id = &ids[0];
    assert!(app.get_progress(id).await.unwrap().is_none());

    let p = app.record_progress(id, update(30.0, 600.0)).await.unwrap();
    assert_eq!(p.lesson_id, *id);
    assert_eq!(p.position, 30.0);
    assert!(!p.completed);
    assert!(p.updated_at > 0);
    assert_eq!(p.href, "/class/8/subject/science-new");

    let stored = app.get_progress(id).await.unwrap().unwrap();
    assert_eq!(stored, p);

    let done = app.complete_lesson(id, update(31.0, 600.0)).await.unwrap();
    assert!(done.completed);
    let again = app.record_progress(id, update(5.0, 0.0)).await.unwrap();
    assert!(again.completed, "completion sticks");
    assert_eq!(again.duration, 600.0, "unknown duration keeps the old one");

    let map = app.progress_map().await.unwrap();
    assert_eq!(map.len(), 1);
    assert!(map[id].completed);

    app.clear_progress(id).await.unwrap();
    assert!(app.get_progress(id).await.unwrap().is_none());
}

#[tokio::test]
async fn progress_needs_a_known_lesson_and_a_sane_position() {
    let (app, _lib, ids) = app_with_lessons().await;
    assert!(matches!(
        app.record_progress("nope", update(1.0, 2.0))
            .await
            .unwrap_err(),
        SikshyaaError::LessonNotFound
    ));
    assert!(matches!(
        app.record_progress(&ids[0], update(-1.0, 2.0))
            .await
            .unwrap_err(),
        SikshyaaError::ProgressNotSaved
    ));
}

#[tokio::test]
async fn continue_watching_and_pruning() {
    let (app, _lib, ids) = app_with_lessons().await;
    let app = app.with_progress_limit(2);
    app.save_progress(&ids[0], &update(30.0, 600.0), 1_000, false)
        .await
        .unwrap();
    app.save_progress(&ids[1], &update(40.0, 600.0), 2_000, false)
        .await
        .unwrap();
    let cw = app.continue_watching(10).await.unwrap();
    assert_eq!(
        cw.iter().map(|p| p.lesson_id.clone()).collect::<Vec<_>>(),
        [ids[1].clone(), ids[0].clone()]
    );
    assert_eq!(app.continue_watching(1).await.unwrap().len(), 1);

    // A third entry pushes out the oldest.
    app.save_progress(&ids[2], &update(50.0, 600.0), 3_000, false)
        .await
        .unwrap();
    let all = app.all_progress().await.unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].lesson_id, ids[2]);
    assert_eq!(all[1].lesson_id, ids[1]);
    assert!(app.get_progress(&ids[0]).await.unwrap().is_none());

    // Finished lessons are not "continue watching".
    app.save_progress(&ids[2], &update(599.0, 600.0), 4_000, false)
        .await
        .unwrap();
    let cw = app.continue_watching(10).await.unwrap();
    assert_eq!(cw.len(), 1);
    assert_eq!(cw[0].lesson_id, ids[1]);
}

#[test]
fn progress_limit_is_at_least_one() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let app = rt.block_on(app()).with_progress_limit(0);
    assert_eq!(app.progress_limit, 1);
}

#[test]
fn progress_records_round_trip() {
    let p = LessonProgress {
        lesson_id: "abc".into(),
        position: 1.5,
        duration: 2.5,
        completed: true,
        updated_at: 9,
        title: "t".into(),
        subtitle: "s".into(),
        href: "/".into(),
    };
    assert_eq!(ProgressRecord::from_progress(&p).into_progress(), p);
    let mut r = ProgressRecord::from_progress(&p);
    r.id = None;
    r.updated_at = -5;
    let q = r.into_progress();
    assert_eq!(q.lesson_id, "");
    assert_eq!(q.updated_at, 0);
}
