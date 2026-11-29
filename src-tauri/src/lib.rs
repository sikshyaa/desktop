//! Tauri integration: startup, managed state, commands and the `media://`
//! protocol. Handlers stay thin; all behaviour lives in `sikshyaa_core`.

use std::collections::HashMap;
use std::path::PathBuf;

use serde::Serialize;
use sikshyaa_core::app::{FileNameTest, PatternInfo, Preview};
use sikshyaa_core::library::views::{
    ClassDetail, ClassSummary, LessonContext, LibraryStatus, SearchResults, SubjectDetail,
};
use sikshyaa_core::library::Teacher;
use sikshyaa_core::pattern::presets::Preset;
use sikshyaa_core::progress::{LessonProgress, ProgressUpdate};
use sikshyaa_core::{NewSource, PatternError, SikshyaaApp, SikshyaaError, Source};
use tauri::{Manager, State};

/// An error the frontend can display; pattern errors carry a position.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CommandError {
    message: String,
    line: Option<usize>,
    column: Option<usize>,
}

impl From<PatternError> for CommandError {
    fn from(e: PatternError) -> Self {
        CommandError {
            message: e.message,
            line: Some(e.line),
            column: Some(e.column),
        }
    }
}

impl From<SikshyaaError> for CommandError {
    fn from(e: SikshyaaError) -> Self {
        match e {
            SikshyaaError::InvalidPattern(p) => p.into(),
            other => CommandError {
                message: other.to_string(),
                line: None,
                column: None,
            },
        }
    }
}

type CmdResult<T> = Result<T, CommandError>;

// ---------------------------------------------------------------- sources

#[tauri::command]
async fn list_sources(app: State<'_, SikshyaaApp>) -> CmdResult<Vec<Source>> {
    Ok(app.list_sources().await?)
}

#[tauri::command]
async fn get_source(app: State<'_, SikshyaaApp>, id: String) -> CmdResult<Source> {
    Ok(app.get_source(&id).await?)
}

#[tauri::command]
async fn create_source(app: State<'_, SikshyaaApp>, source: NewSource) -> CmdResult<Source> {
    Ok(app.create_source(source).await?)
}

#[tauri::command]
async fn edit_source(
    app: State<'_, SikshyaaApp>,
    id: String,
    source: NewSource,
) -> CmdResult<Source> {
    Ok(app.edit_source(&id, source).await?)
}

#[tauri::command]
async fn delete_source(app: State<'_, SikshyaaApp>, id: String) -> CmdResult<()> {
    Ok(app.delete_source(&id).await?)
}

// ---------------------------------------------------------------- patterns

#[tauri::command]
fn presets() -> Vec<Preset> {
    SikshyaaApp::presets().to_vec()
}

#[tauri::command]
fn check_pattern(pattern: String) -> CmdResult<PatternInfo> {
    Ok(SikshyaaApp::check_pattern(&pattern)?)
}

#[tauri::command]
fn test_file_name(pattern: String, file_name: String) -> CmdResult<FileNameTest> {
    Ok(SikshyaaApp::test_file_name(&pattern, &file_name)?)
}

#[tauri::command]
async fn preview_source(path: String, pattern: String, limit: usize) -> CmdResult<Preview> {
    tauri::async_runtime::spawn_blocking(move || {
        SikshyaaApp::preview_source(&path, &pattern, limit)
    })
    .await
    .map_err(|e| CommandError {
        message: e.to_string(),
        line: None,
        column: None,
    })?
    .map_err(Into::into)
}

// ----------------------------------------------------------------- library

#[tauri::command]
async fn rescan(app: State<'_, SikshyaaApp>) -> CmdResult<LibraryStatus> {
    Ok(app.rescan().await?)
}

#[tauri::command]
fn library_status(app: State<'_, SikshyaaApp>) -> LibraryStatus {
    app.library_status()
}

#[tauri::command]
fn list_classes(app: State<'_, SikshyaaApp>) -> Vec<ClassSummary> {
    app.classes()
}

#[tauri::command]
fn get_class(
    app: State<'_, SikshyaaApp>,
    number: u32,
    syllabus: Option<String>,
) -> Option<ClassDetail> {
    app.class(number, syllabus.as_deref())
}

#[tauri::command]
fn get_subject(app: State<'_, SikshyaaApp>, class: u32, slug: String) -> Option<SubjectDetail> {
    app.subject(class, &slug)
}

#[tauri::command]
fn get_lesson(app: State<'_, SikshyaaApp>, id: String) -> Option<LessonContext> {
    app.lesson(&id)
}

#[tauri::command]
fn list_teachers(app: State<'_, SikshyaaApp>) -> Vec<Teacher> {
    app.teachers()
}

#[tauri::command]
fn search(app: State<'_, SikshyaaApp>, query: String, limit: usize) -> SearchResults {
    app.search(&query, limit)
}

// ---------------------------------------------------------------- progress

#[tauri::command]
async fn record_progress(
    app: State<'_, SikshyaaApp>,
    lesson_id: String,
    update: ProgressUpdate,
) -> CmdResult<LessonProgress> {
    Ok(app.record_progress(&lesson_id, update).await?)
}

#[tauri::command]
async fn complete_lesson(
    app: State<'_, SikshyaaApp>,
    lesson_id: String,
    update: ProgressUpdate,
) -> CmdResult<LessonProgress> {
    Ok(app.complete_lesson(&lesson_id, update).await?)
}

#[tauri::command]
async fn progress_map(app: State<'_, SikshyaaApp>) -> CmdResult<HashMap<String, LessonProgress>> {
    Ok(app.progress_map().await?)
}

#[tauri::command]
async fn continue_watching(
    app: State<'_, SikshyaaApp>,
    limit: usize,
) -> CmdResult<Vec<LessonProgress>> {
    Ok(app.continue_watching(limit).await?)
}

#[tauri::command]
async fn clear_progress(app: State<'_, SikshyaaApp>, lesson_id: String) -> CmdResult<()> {
    Ok(app.clear_progress(&lesson_id).await?)
}

/// `DLC` next to the executable, falling back to `DLC` in the working
/// directory, like the original app.
fn default_library_folder() -> Option<PathBuf> {
    let next_to_exe = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("DLC")));
    let in_cwd = std::env::current_dir().ok().map(|dir| dir.join("DLC"));
    next_to_exe
        .into_iter()
        .chain(in_cwd)
        .find(|candidate| candidate.is_dir())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Load local development settings before reading RUST_LOG.
    let _ = dotenvy::dotenv();

    let filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        tracing_subscriber::EnvFilter::new("desktop_lib=debug,sikshyaa_core=debug,surrealdb=info")
    });

    // `try_init` keeps startup safe if another integration already installed a subscriber.
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .try_init();

    tracing::info!("starting Sikshyaa desktop application");

    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data_dir)?;

            let database_path = app_data_dir.join("sikshyaa.db");
            tracing::info!(path = ?database_path, "initializing SurrealDB");
            let sikshyaa_app = tauri::async_runtime::block_on(async {
                let sikshyaa_app = SikshyaaApp::with_file_surreal(&database_path).await?;
                if let Some(folder) = default_library_folder() {
                    sikshyaa_app.seed_default_source(&folder).await?;
                }
                sikshyaa_app.rescan().await?;
                Ok::<_, SikshyaaError>(sikshyaa_app)
            })?;

            app.manage(sikshyaa_app);
            tracing::info!("SurrealDB initialized successfully");
            Ok(())
        })
        .register_asynchronous_uri_scheme_protocol("media", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                let id = request.uri().path().trim_start_matches('/').to_string();
                let range = request
                    .headers()
                    .get("range")
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_string);
                let media = app
                    .state::<SikshyaaApp>()
                    .serve_media(&id, range.as_deref());
                let mut response = tauri::http::Response::builder()
                    .status(media.status)
                    .header("Access-Control-Allow-Origin", "*");
                for (name, value) in &media.headers {
                    response = response.header(*name, value);
                }
                let response = response.body(media.body).unwrap_or_else(|_| {
                    tauri::http::Response::builder()
                        .status(500)
                        .body(Vec::new())
                        .expect("an empty response is always valid")
                });
                responder.respond(response);
            });
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            list_sources,
            get_source,
            create_source,
            edit_source,
            delete_source,
            presets,
            check_pattern,
            test_file_name,
            preview_source,
            rescan,
            library_status,
            list_classes,
            get_class,
            get_subject,
            get_lesson,
            list_teachers,
            search,
            record_progress,
            complete_lesson,
            progress_map,
            continue_watching,
            clear_progress,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
