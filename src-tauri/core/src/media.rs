//! Serves lesson video files with HTTP range support, so the player can
//! seek without loading whole files into memory.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// Largest body returned for one request; the player asks for more as it
/// needs it.
pub const MAX_CHUNK: u64 = 4 * 1024 * 1024;

/// A protocol-independent HTTP response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaResponse {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

impl MediaResponse {
    fn empty(status: u16) -> Self {
        MediaResponse {
            status,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// The byte range a request asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeRequest {
    /// No (usable) Range header.
    Full,
    /// Inclusive start and end, already clamped to the file.
    Bytes(u64, u64),
    /// The range lies outside the file.
    Unsatisfiable,
}

/// Parses a `Range: bytes=...` header against a file of `len` bytes. Only
/// the first range of a multi-range request is honoured; malformed headers
/// are ignored, as HTTP allows.
pub fn parse_range(header: Option<&str>, len: u64) -> RangeRequest {
    let Some(spec) = header.and_then(|h| h.trim().strip_prefix("bytes=")) else {
        return RangeRequest::Full;
    };
    let first = spec.split(',').next().unwrap_or("").trim();
    let Some((start, end)) = first.split_once('-') else {
        return RangeRequest::Full;
    };
    let (start, end) = (start.trim(), end.trim());
    let parsed = match (start.parse::<u64>(), end.parse::<u64>()) {
        (Ok(s), Ok(e)) if s <= e => Some((s, e)),
        (Ok(s), Err(_)) if end.is_empty() => Some((s, u64::MAX)),
        (Err(_), Ok(n)) if start.is_empty() => {
            if n == 0 {
                return RangeRequest::Unsatisfiable;
            }
            Some((len.saturating_sub(n), u64::MAX))
        }
        _ => None,
    };
    match parsed {
        None => RangeRequest::Full,
        Some((s, _)) if s >= len => RangeRequest::Unsatisfiable,
        Some((s, e)) => RangeRequest::Bytes(s, e.min(len - 1)),
    }
}

/// MIME type for a video file, by extension.
pub fn content_type(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "mov" => "video/quicktime",
        "ogv" => "video/ogg",
        _ => "application/octet-stream",
    }
}

/// Builds the response for a lesson's file (`None` when the lesson does not
/// exist) and the request's Range header.
pub fn serve(file: Option<&Path>, range: Option<&str>) -> MediaResponse {
    let Some(path) = file else {
        return MediaResponse::empty(404);
    };
    match read(path, range) {
        Ok(r) => r,
        Err(_) => MediaResponse::empty(404),
    }
}

fn read(path: &Path, range: Option<&str>) -> std::io::Result<MediaResponse> {
    let mut f = File::open(path)?;
    let len = f.metadata()?.len();
    let mut headers = vec![
        ("Content-Type", content_type(path).to_string()),
        ("Accept-Ranges", "bytes".to_string()),
    ];
    let (status, start, end) = match parse_range(range, len) {
        RangeRequest::Unsatisfiable => {
            headers.push(("Content-Range", format!("bytes */{len}")));
            return Ok(MediaResponse {
                status: 416,
                headers,
                body: Vec::new(),
            });
        }
        // Small files are sent whole; big ones in chunks even when no range
        // was asked for, which media players handle.
        RangeRequest::Full if len <= MAX_CHUNK => (200, 0, len.saturating_sub(1)),
        RangeRequest::Full => (206, 0, MAX_CHUNK - 1),
        RangeRequest::Bytes(s, e) => (206, s, e.min(s + MAX_CHUNK - 1)),
    };
    let size = if len == 0 { 0 } else { end - start + 1 };
    let mut body = vec![0; size as usize];
    f.seek(SeekFrom::Start(start))?;
    f.read_exact(&mut body)?;
    headers.push(("Content-Length", size.to_string()));
    if status == 206 {
        headers.push(("Content-Range", format!("bytes {start}-{end}/{len}")));
    }
    Ok(MediaResponse {
        status,
        headers,
        body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn parses_ranges() {
        use RangeRequest::*;
        assert_eq!(parse_range(None, 100), Full);
        assert_eq!(parse_range(Some("items=0-1"), 100), Full);
        assert_eq!(parse_range(Some("bytes=0-9"), 100), Bytes(0, 9));
        assert_eq!(
            parse_range(Some(" bytes= 10 - 19 , 30-40"), 100),
            Bytes(10, 19)
        );
        assert_eq!(parse_range(Some("bytes=90-"), 100), Bytes(90, 99));
        assert_eq!(parse_range(Some("bytes=50-500"), 100), Bytes(50, 99));
        assert_eq!(parse_range(Some("bytes=-10"), 100), Bytes(90, 99));
        assert_eq!(parse_range(Some("bytes=-500"), 100), Bytes(0, 99));
        assert_eq!(parse_range(Some("bytes=-0"), 100), Unsatisfiable);
        assert_eq!(parse_range(Some("bytes=100-"), 100), Unsatisfiable);
        assert_eq!(parse_range(Some("bytes=9-1"), 100), Full);
        assert_eq!(parse_range(Some("bytes=abc"), 100), Full);
        assert_eq!(parse_range(Some("bytes=a-b"), 100), Full);
    }

    #[test]
    fn content_types() {
        for (name, want) in [
            ("a.MP4", "video/mp4"),
            ("a.m4v", "video/mp4"),
            ("a.webm", "video/webm"),
            ("a.mkv", "video/x-matroska"),
            ("a.mov", "video/quicktime"),
            ("a.ogv", "video/ogg"),
            ("a.bin", "application/octet-stream"),
            ("noext", "application/octet-stream"),
        ] {
            assert_eq!(content_type(Path::new(name)), want);
        }
    }

    fn file_with(bytes: &[u8]) -> tempfile::TempPath {
        let mut f = tempfile::Builder::new().suffix(".mp4").tempfile().unwrap();
        f.write_all(bytes).unwrap();
        f.into_temp_path()
    }

    #[test]
    fn serves_whole_small_files_and_ranges() {
        let path = file_with(b"0123456789");
        let r = serve(Some(&path), None);
        assert_eq!(r.status, 200);
        assert_eq!(r.body, b"0123456789");
        assert_eq!(r.header("content-type"), Some("video/mp4"));
        assert_eq!(r.header("Content-Length"), Some("10"));
        assert_eq!(r.header("Accept-Ranges"), Some("bytes"));
        assert_eq!(r.header("Content-Range"), None);

        let r = serve(Some(&path), Some("bytes=2-4"));
        assert_eq!(r.status, 206);
        assert_eq!(r.body, b"234");
        assert_eq!(r.header("Content-Range"), Some("bytes 2-4/10"));

        let r = serve(Some(&path), Some("bytes=20-"));
        assert_eq!(r.status, 416);
        assert_eq!(r.header("Content-Range"), Some("bytes */10"));
    }

    #[test]
    fn empty_files() {
        let path = file_with(b"");
        let r = serve(Some(&path), None);
        assert_eq!(r.status, 200);
        assert!(r.body.is_empty());
    }

    #[test]
    fn large_files_are_chunked() {
        let data = vec![7u8; (MAX_CHUNK + 10) as usize];
        let path = file_with(&data);
        let r = serve(Some(&path), None);
        assert_eq!(r.status, 206);
        assert_eq!(r.body.len() as u64, MAX_CHUNK);
        assert_eq!(
            r.header("Content-Range"),
            Some(format!("bytes 0-{}/{}", MAX_CHUNK - 1, MAX_CHUNK + 10).as_str())
        );
        let r = serve(Some(&path), Some("bytes=5-"));
        assert_eq!(r.body.len() as u64, MAX_CHUNK);
        let r = serve(Some(&path), Some(&format!("bytes={}-", MAX_CHUNK)));
        assert_eq!(r.body.len(), 10);
    }

    #[test]
    fn missing_lessons_and_files_are_404() {
        assert_eq!(serve(None, None).status, 404);
        assert_eq!(
            serve(Some(Path::new("/definitely/not/here.mp4")), None).status,
            404
        );
        assert_eq!(serve(None, None).header("x"), None);
    }
}
