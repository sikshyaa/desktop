//! Watch-progress rules: when to resume, when a lesson counts as watched.

use serde::{Deserialize, Serialize};

/// Positions closer than this to the start are not worth resuming.
pub const MIN_RESUME_SECONDS: f64 = 10.0;
/// A lesson counts as watched within this many seconds of the end (for
/// videos at least 5x this long)...
pub const END_MARGIN_SECONDS: f64 = 15.0;
/// ...or once this fraction of it has played.
pub const COMPLETE_FRACTION: f64 = 0.95;
/// Oldest entries beyond this are dropped to keep storage small.
pub const MAX_ENTRIES: usize = 500;

/// Saved progress for one lesson.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonProgress {
    pub lesson_id: String,
    /// Last playback position, in seconds.
    pub position: f64,
    /// Video length in seconds (0 if unknown).
    pub duration: f64,
    /// True once the lesson has been watched to (nearly) the end.
    pub completed: bool,
    /// Milliseconds since the epoch; orders "Continue watching".
    pub updated_at: u64,
    /// Display details, so "Continue watching" works without a rescan.
    pub title: String,
    pub subtitle: String,
    pub href: String,
}

/// A playback position reported by the player.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressUpdate {
    pub position: f64,
    pub duration: f64,
    pub title: String,
    pub subtitle: String,
    pub href: String,
}

pub fn is_complete(position: f64, duration: f64) -> bool {
    if duration.is_nan() || duration <= 0.0 {
        return false;
    }
    if position / duration >= COMPLETE_FRACTION {
        return true;
    }
    // The end margin (credits, "thank you") only makes sense for videos long
    // enough that it is a small part of them; short clips need 95%.
    duration >= 5.0 * END_MARGIN_SECONDS && duration - position <= END_MARGIN_SECONDS
}

/// Where to resume a lesson, or `None` to start from the beginning.
pub fn resume_position(p: Option<&LessonProgress>) -> Option<f64> {
    let p = p?;
    if p.completed || p.position < MIN_RESUME_SECONDS || is_complete(p.position, p.duration) {
        return None;
    }
    Some(p.position)
}

/// How much of the lesson has been watched, from 0 to 1.
pub fn watched_fraction(p: Option<&LessonProgress>) -> f64 {
    match p {
        None => 0.0,
        Some(p) if p.completed => 1.0,
        Some(p) if p.duration > 0.0 => (p.position / p.duration).clamp(0.0, 1.0),
        Some(_) => 0.0,
    }
}

/// Applies a playback update to the previous progress. Returns `None` for a
/// meaningless position. Once completed, a lesson stays completed.
pub fn apply(
    previous: Option<&LessonProgress>,
    lesson_id: &str,
    u: &ProgressUpdate,
    now: u64,
    mark_complete: bool,
) -> Option<LessonProgress> {
    if !u.position.is_finite() || u.position < 0.0 {
        return None;
    }
    let duration = if u.duration.is_finite() && u.duration > 0.0 {
        u.duration
    } else {
        previous.map_or(0.0, |p| p.duration)
    };
    Some(LessonProgress {
        lesson_id: lesson_id.to_string(),
        position: u.position,
        duration,
        completed: mark_complete
            || previous.is_some_and(|p| p.completed)
            || is_complete(u.position, duration),
        updated_at: now,
        title: u.title.clone(),
        subtitle: u.subtitle.clone(),
        href: sanitize_href(&u.href),
    })
}

/// Keeps only same-app paths like `/class/8`; anything else (`//host`,
/// `/\host`, `https://...`) becomes `/`.
pub fn sanitize_href(href: &str) -> String {
    let mut chars = href.chars();
    match (chars.next(), chars.next()) {
        (Some('/'), Some('/' | '\\')) => "/".into(),
        (Some('/'), _) => href.to_string(),
        _ => "/".into(),
    }
}

/// Lessons started but not finished, most recent first.
pub fn continue_watching(mut all: Vec<LessonProgress>, limit: usize) -> Vec<LessonProgress> {
    all.retain(|p| resume_position(Some(p)).is_some());
    all.sort_by_key(|p| std::cmp::Reverse(p.updated_at));
    all.truncate(limit);
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn progress(position: f64, duration: f64, completed: bool, updated_at: u64) -> LessonProgress {
        LessonProgress {
            lesson_id: format!("l{updated_at}"),
            position,
            duration,
            completed,
            updated_at,
            title: "T".into(),
            subtitle: "S".into(),
            href: "/".into(),
        }
    }

    fn update(position: f64, duration: f64) -> ProgressUpdate {
        ProgressUpdate {
            position,
            duration,
            title: "Lesson".into(),
            subtitle: "Class 8".into(),
            href: "/class/8".into(),
        }
    }

    #[test]
    fn completion_rules() {
        assert!(!is_complete(10.0, 0.0));
        assert!(!is_complete(10.0, f64::NAN));
        assert!(is_complete(95.0, 100.0));
        assert!(!is_complete(80.0, 100.0));
        // Long enough video: within the end margin counts before 95%.
        assert!(is_complete(86.0, 100.0));
        assert!(!is_complete(560.0, 600.0));
        // Short clip: the margin does not apply.
        assert!(!is_complete(50.0, 60.0));
    }

    #[test]
    fn resume_rules() {
        assert_eq!(resume_position(None), None);
        assert_eq!(
            resume_position(Some(&progress(30.0, 600.0, false, 1))),
            Some(30.0)
        );
        assert_eq!(resume_position(Some(&progress(5.0, 600.0, false, 1))), None);
        assert_eq!(resume_position(Some(&progress(30.0, 600.0, true, 1))), None);
        assert_eq!(
            resume_position(Some(&progress(599.0, 600.0, false, 1))),
            None
        );
        assert_eq!(
            resume_position(Some(&progress(30.0, 0.0, false, 1))),
            Some(30.0)
        );
    }

    #[test]
    fn watched_fractions() {
        assert_eq!(watched_fraction(None), 0.0);
        assert_eq!(watched_fraction(Some(&progress(1.0, 10.0, true, 1))), 1.0);
        assert_eq!(watched_fraction(Some(&progress(5.0, 10.0, false, 1))), 0.5);
        assert_eq!(watched_fraction(Some(&progress(50.0, 10.0, false, 1))), 1.0);
        assert_eq!(watched_fraction(Some(&progress(5.0, 0.0, false, 1))), 0.0);
    }

    #[test]
    fn apply_records_updates() {
        let p = apply(None, "a", &update(30.0, 600.0), 7, false).unwrap();
        assert_eq!(p.lesson_id, "a");
        assert_eq!(p.position, 30.0);
        assert_eq!(p.duration, 600.0);
        assert!(!p.completed);
        assert_eq!(p.updated_at, 7);
        assert_eq!(p.href, "/class/8");

        // Unknown duration keeps the previous one.
        let q = apply(Some(&p), "a", &update(40.0, f64::NAN), 8, false).unwrap();
        assert_eq!(q.duration, 600.0);
        let q = apply(None, "a", &update(40.0, 0.0), 8, false).unwrap();
        assert_eq!(q.duration, 0.0);

        // Completion sticks, and can be forced.
        let done = apply(Some(&p), "a", &update(599.0, 600.0), 9, false).unwrap();
        assert!(done.completed);
        let rewatch = apply(Some(&done), "a", &update(1.0, 600.0), 10, false).unwrap();
        assert!(rewatch.completed);
        assert!(
            apply(None, "a", &update(1.0, 600.0), 10, true)
                .unwrap()
                .completed
        );

        // Nonsense positions are ignored.
        assert!(apply(None, "a", &update(-1.0, 600.0), 1, false).is_none());
        assert!(apply(None, "a", &update(f64::INFINITY, 600.0), 1, false).is_none());
    }

    #[test]
    fn hrefs_are_limited_to_app_paths() {
        assert_eq!(sanitize_href("/class/8"), "/class/8");
        assert_eq!(sanitize_href("/"), "/");
        assert_eq!(sanitize_href("//evil.example"), "/");
        assert_eq!(sanitize_href("/\\evil"), "/");
        assert_eq!(sanitize_href("https://x"), "/");
        assert_eq!(sanitize_href(""), "/");
    }

    #[test]
    fn continue_watching_orders_unfinished_lessons() {
        let all = vec![
            progress(30.0, 600.0, false, 1),
            progress(30.0, 600.0, true, 2),
            progress(40.0, 600.0, false, 3),
            progress(2.0, 600.0, false, 4),
            progress(50.0, 600.0, false, 5),
        ];
        let got = continue_watching(all, 2);
        let ids: Vec<_> = got.iter().map(|p| p.lesson_id.as_str()).collect();
        assert_eq!(ids, ["l5", "l3"]);
    }
}
