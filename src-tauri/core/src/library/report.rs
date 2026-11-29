//! Text report used by the `sikshyaa-check` command-line tool.

use std::fmt::Write;
use std::path::Path;

use super::{Index, ScanSource, build};
use crate::pattern::Pattern;

/// The result of checking a folder: what to print and the exit status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckOutcome {
    pub output: String,
    /// 0 when every video was read, 1 when some were skipped, 2 when the
    /// check itself could not run.
    pub exit_code: i32,
}

/// Checks that every video in `folder` is named the way `pattern` expects,
/// using exactly the same scanner as the app.
pub fn check_folder(folder: &Path, pattern: &str, verbose: bool) -> CheckOutcome {
    let compiled = match Pattern::compile(pattern) {
        Ok(p) => p,
        Err(e) => {
            return CheckOutcome {
                output: format!("error: the pattern does not compile: {e}\n"),
                exit_code: 2,
            };
        }
    };
    if !folder.is_dir() {
        return CheckOutcome {
            output: format!(
                "error: folder {:?} does not exist\n",
                folder.display().to_string()
            ),
            exit_code: 2,
        };
    }
    let index = build(&[ScanSource {
        id: "check".into(),
        name: folder.display().to_string(),
        path: folder.to_path_buf(),
        pattern: pattern.into(),
    }]);
    CheckOutcome {
        output: render(&index, verbose, &compiled.templates()),
        exit_code: i32::from(!index.skipped.is_empty()),
    }
}

/// Renders an index as a human-readable report.
pub fn render(index: &Index, verbose: bool, templates: &[&str]) -> String {
    let mut out = String::new();
    if verbose {
        for c in &index.classes {
            let _ = writeln!(out, "Class {}", c.number);
            for s in &c.subjects {
                let _ = writeln!(out, "  {} ({} syllabus)", s.name, s.syllabus.as_str());
                for ch in &s.chapters {
                    let _ = writeln!(out, "    Chapter {}: {}", ch.number, ch.title);
                    for l in &ch.lessons {
                        let _ = writeln!(out, "      {}  {}  [{}]", l.number, l.title, l.teacher);
                    }
                }
            }
        }
        out.push('\n');
    }
    if !index.warnings.is_empty() {
        out.push_str("Warnings (these files are included, but check them):\n");
        for w in &index.warnings {
            let _ = writeln!(out, "  {}\n      {}", w.path, w.message);
        }
        out.push('\n');
    }
    if !index.skipped.is_empty() {
        out.push_str("Skipped (these files will NOT appear in the app):\n");
        for s in &index.skipped {
            let _ = writeln!(out, "  {}\n      {}", s.path, s.message);
        }
        out.push('\n');
        out.push_str("Expected file names like:\n");
        for t in templates {
            let _ = writeln!(out, "  {t}");
        }
        out.push('\n');
    }
    let _ = writeln!(
        out,
        "{} lessons in {} classes, {} warnings, {} skipped",
        index.lesson_count(),
        index.classes.len(),
        index.warnings.len(),
        index.skipped.len()
    );
    out
}
