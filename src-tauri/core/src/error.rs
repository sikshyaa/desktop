use thiserror::Error;

use crate::pattern::PatternError;

#[derive(Debug, Error)]
pub enum SikshyaaError {
    #[error("database error: {0}")]
    Database(#[from] surrealdb::Error),

    #[error("source not found")]
    SourceNotFound,

    #[error("source could not be saved")]
    SourceNotSaved,

    #[error("the source folder does not exist or is not a folder")]
    InvalidVideoDirectory,

    #[error("the source needs a name")]
    MissingName,

    #[error("the pattern does not compile: {0}")]
    InvalidPattern(#[from] PatternError),

    #[error("lesson not found")]
    LessonNotFound,

    #[error("progress could not be saved")]
    ProgressNotSaved,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        let e = SikshyaaError::from(PatternError::new(1, 2, "bad"));
        assert_eq!(
            e.to_string(),
            "the pattern does not compile: line 1, column 2: bad"
        );
        assert_eq!(
            SikshyaaError::SourceNotFound.to_string(),
            "source not found"
        );
    }
}
