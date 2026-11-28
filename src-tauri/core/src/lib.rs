//! Sikshyaa's domain: the pattern language, the video library built from
//! sources, watch progress, and the [`SikshyaaApp`] façade that persists
//! sources and progress in SurrealDB.

pub mod app;
pub mod catalog;
pub mod error;
pub mod library;
pub mod media;
pub mod models;
pub mod pattern;
pub mod progress;

pub use app::SikshyaaApp;
pub use error::SikshyaaError;
pub use models::source::{NewSource, Source};
pub use pattern::{Pattern, PatternError};
