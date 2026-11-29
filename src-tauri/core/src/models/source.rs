//! A source is a folder of videos plus the pattern program that reads their
//! names. Several sources may point at the same folder with different
//! patterns.

use serde::{Deserialize, Serialize};
use surrealdb::types::{RecordId, RecordIdKey, SurrealValue};

pub const SOURCE_TABLENAME: &str = "source";

/// A saved source, as shown to the app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub id: String,
    pub name: String,
    pub path: String,
    pub pattern: String,
}

/// The editable fields of a source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSource {
    pub name: String,
    pub path: String,
    pub pattern: String,
}

impl NewSource {
    pub fn new(
        name: impl Into<String>,
        path: impl Into<String>,
        pattern: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            path: path.into(),
            pattern: pattern.into(),
        }
    }
}

/// How a source is stored in SurrealDB.
#[derive(Debug, Clone, SurrealValue)]
pub(crate) struct SourceRecord {
    pub id: Option<RecordId>,
    /// Optional so sources saved before names existed still load.
    pub name: Option<String>,
    pub path: String,
    pub pattern: String,
}

impl SourceRecord {
    pub fn from_new(s: NewSource) -> Self {
        Self {
            id: None,
            name: Some(s.name),
            path: s.path,
            pattern: s.pattern,
        }
    }

    pub fn into_source(self) -> Source {
        Source {
            id: self.id.map(|id| key_string(&id.key)).unwrap_or_default(),
            name: self.name.unwrap_or_else(|| folder_name(&self.path)),
            path: self.path,
            pattern: self.pattern,
        }
    }
}

/// The last component of a folder path, used when a source has no name.
fn folder_name(path: &str) -> String {
    path.rsplit(['/', '\\'])
        .find(|p| !p.is_empty())
        .unwrap_or(path)
        .to_string()
}

pub(crate) fn record_id(id: &str) -> RecordId {
    RecordId::new(SOURCE_TABLENAME, id)
}

pub(crate) fn key_string(key: &RecordIdKey) -> String {
    match key {
        RecordIdKey::String(s) => s.clone(),
        RecordIdKey::Number(n) => n.to_string(),
        other => format!("{other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_convert_to_sources() {
        let mut r = SourceRecord::from_new(NewSource::new("DLC", "/videos", "match \"{class}\""));
        assert_eq!(r.clone().into_source().id, "");
        r.id = Some(record_id("abc"));
        let s = r.clone().into_source();
        assert_eq!(s.id, "abc");
        assert_eq!(s.name, "DLC");
        assert_eq!(s.path, "/videos");
        assert_eq!(s.pattern, "match \"{class}\"");
        r.id = Some(RecordId::new(SOURCE_TABLENAME, 42i64));
        assert_eq!(r.into_source().id, "42");
    }

    #[test]
    fn sources_saved_without_a_name_use_the_folder_name() {
        let r = SourceRecord {
            id: Some(record_id("old")),
            name: None,
            path: "C:\\Videos\\DLC\\".into(),
            pattern: String::new(),
        };
        assert_eq!(r.into_source().name, "DLC");
        assert_eq!(folder_name("/srv/videos"), "videos");
        assert_eq!(folder_name(""), "");
    }

    #[test]
    fn unusual_keys_still_render() {
        let k = RecordIdKey::Array(Default::default());
        assert!(!key_string(&k).is_empty());
    }
}
