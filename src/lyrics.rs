use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct LyricsLine {
    pub timestamp: Duration,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Lyrics {
    pub lines: Vec<LyricsLine>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub offset: i64,
}

impl Lyrics {
    pub fn empty() -> Self {
        Lyrics { lines: Vec::new(), title: None, artist: None, offset: 0 }
    }

    pub fn is_empty(&self) -> bool { self.lines.is_empty() }

    pub fn current_line(&self, elapsed: Duration) -> Option<&LyricsLine> {
        if self.lines.is_empty() { return None; }
        let mut current = &self.lines[0];
        for line in &self.lines {
            if line.timestamp <= elapsed {
                current = line;
            } else {
                break;
            }
        }
        if current.timestamp <= elapsed {
            Some(current)
        } else {
            None
        }
    }

    pub fn next_line_index(&self, elapsed: Duration) -> Option<usize> {
        self.lines.iter().position(|l| l.timestamp > elapsed)
    }

    pub fn current_line_index(&self, elapsed: Duration) -> Option<usize> {
        self.next_line_index(elapsed).map(|i| i.saturating_sub(1))
            .or_else(|| if !self.lines.is_empty() { Some(self.lines.len() - 1) } else { None })
    }
}

pub fn find_lrc_file(audio_path: &Path) -> Option<PathBuf> {
    let mut candidate = audio_path.to_path_buf();
    candidate.set_extension("lrc");
    if candidate.exists() { return Some(candidate); }

    if let Some(stem) = audio_path.file_stem() {
        if let Some(parent) = audio_path.parent() {
            let alt = parent.join(format!("{}.lrc", stem.to_string_lossy()));
            if alt.exists() { return Some(alt); }
        }
    }
    None
}

pub fn parse_lrc(path: &Path) -> Result<Lyrics, String> {
    let content = fs::read_to_string(path).map_err(|e| format!("Cannot read LRC: {}", e))?;
    let mut lines = Vec::new();
    let mut title: Option<String> = None;
    let mut artist: Option<String> = None;
    let mut offset: i64 = 0;

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() { continue; }

        if let Some(tag) = parse_tag(line, "ti") {
            title = Some(tag.to_string());
            continue;
        }
        if let Some(tag) = parse_tag(line, "ar") {
            artist = Some(tag.to_string());
            continue;
        }
        if let Some(tag) = parse_tag(line, "offset") {
            offset = tag.parse::<i64>().unwrap_or(0);
            continue;
        }

        if !line.starts_with('[') { continue; }

        let text_start = match line.rfind(']') {
            Some(pos) => pos + 1,
            None => continue,
        };
        let text = line[text_start..].to_string();
        let ts_part = &line[..text_start];

        let mut pos = 0;
        while pos < ts_part.len() {
            if !ts_part[pos..].starts_with('[') { break; }
            let end = match ts_part[pos..].find(']') {
                Some(e) => pos + e,
                None => break,
            };
            let ts_str = &ts_part[pos + 1..end];
            pos = end + 1;

            if let Some(ts) = parse_timestamp(ts_str) {
                lines.push(LyricsLine { timestamp: ts, text: text.clone() });
            }
        }
    }

    lines.sort_by(|a, b| a.timestamp.partial_cmp(&b.timestamp).unwrap_or(Ordering::Equal));

    if offset != 0 {
        let adj = Duration::from_millis(offset as u64);
        for line in &mut lines {
            line.timestamp = line.timestamp.saturating_add(adj);
        }
    }

    Ok(Lyrics { lines, title, artist, offset })
}

fn parse_timestamp(s: &str) -> Option<Duration> {
    let s = s.trim();
    if let Some(pos) = s.find(':') {
        let minutes: u64 = s[..pos].parse().ok()?;
        let rest = &s[pos + 1..];
        if let Some(dot) = rest.find('.') {
            let seconds: u64 = rest[..dot].parse().ok()?;
            let millis: u64 = rest[dot + 1..].parse().ok()?;
            Some(Duration::from_millis(minutes * 60_000 + seconds * 1000 + millis * 10))
        } else {
            let seconds: f64 = rest.parse().ok()?;
            Some(Duration::from_secs_f64(minutes as f64 * 60.0 + seconds))
        }
    } else {
        None
    }
}

fn parse_tag<'a>(line: &'a str, tag: &str) -> Option<&'a str> {
    let expected = &format!("[{tag}:");
    let line_trimmed = line.trim();
    if line_trimmed.starts_with(expected) {
        let val = &line_trimmed[expected.len()..];
        val.strip_suffix(']').or(Some(val)).map(|s| s.trim())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn create_test_lrc(dir: &Path, content: &str) -> PathBuf {
        let path = dir.join("test.lrc");
        let mut f = fs::File::create(&path).unwrap();
        write!(f, "{}", content).unwrap();
        path
    }

    #[test]
    fn test_parse_simple_lrc() {
        let dir = std::env::temp_dir().join("tmusic10_lrc_test1");
        fs::create_dir_all(&dir).ok();
        let path = create_test_lrc(&dir,
            "[00:01.00]Line one\n[00:02.50]Line two\n[00:05.00]Line three\n");
        let lyrics = parse_lrc(&path).unwrap();
        assert_eq!(lyrics.lines.len(), 3);
        assert_eq!(lyrics.lines[0].text, "Line one");
        assert_eq!(lyrics.lines[1].text, "Line two");
        assert_eq!(lyrics.lines[2].text, "Line three");
        assert!((lyrics.lines[1].timestamp.as_secs_f64() - 2.5).abs() < 0.01);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_parse_with_tags() {
        let dir = std::env::temp_dir().join("tmusic10_lrc_test2");
        fs::create_dir_all(&dir).ok();
        let path = create_test_lrc(&dir,
            "[ti:My Song]\n[ar:My Artist]\n[00:01.00]Hello\n");
        let lyrics = parse_lrc(&path).unwrap();
        assert_eq!(lyrics.title.unwrap(), "My Song");
        assert_eq!(lyrics.artist.unwrap(), "My Artist");
        assert_eq!(lyrics.lines.len(), 1);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_current_line() {
        let lyrics = Lyrics {
            lines: vec![
                LyricsLine { timestamp: Duration::from_secs(1), text: "First".to_string() },
                LyricsLine { timestamp: Duration::from_secs(3), text: "Second".to_string() },
            ],
            title: None, artist: None, offset: 0,
        };
        assert_eq!(lyrics.current_line(Duration::from_secs(0)).map(|l| l.text.as_str()), None);
        assert_eq!(lyrics.current_line(Duration::from_secs(1)).map(|l| l.text.as_str()), Some("First"));
        assert_eq!(lyrics.current_line(Duration::from_secs(2)).map(|l| l.text.as_str()), Some("First"));
        assert_eq!(lyrics.current_line(Duration::from_secs(3)).map(|l| l.text.as_str()), Some("Second"));
        assert_eq!(lyrics.current_line(Duration::from_secs(5)).map(|l| l.text.as_str()), Some("Second"));
    }

    #[test]
    fn test_find_lrc_nonexistent() {
        let path = Path::new("/nonexistent/song.mp3");
        assert!(find_lrc_file(path).is_none());
    }

    #[test]
    fn test_parse_with_offset() {
        let dir = std::env::temp_dir().join("tmusic10_lrc_test3");
        fs::create_dir_all(&dir).ok();
        let path = create_test_lrc(&dir,
            "[offset:-500]\n[00:01.00]Offset test\n");
        let lyrics = parse_lrc(&path).unwrap();
        assert_eq!(lyrics.offset, -500);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_parse_multi_timestamp() {
        let dir = std::env::temp_dir().join("tmusic10_lrc_test4");
        fs::create_dir_all(&dir).ok();
        let path = create_test_lrc(&dir,
            "[00:01.00][00:02.00]Repeated line\n");
        let lyrics = parse_lrc(&path).unwrap();
        assert_eq!(lyrics.lines.len(), 2);
        assert_eq!(lyrics.lines[0].text, "Repeated line");
        assert_eq!(lyrics.lines[1].text, "Repeated line");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_lyrics_empty() {
        let lyrics = Lyrics::empty();
        assert!(lyrics.is_empty());
        assert!(lyrics.current_line(Duration::ZERO).is_none());
    }
}
