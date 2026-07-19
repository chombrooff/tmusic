use std::path::{Path, PathBuf};

use crate::browser::model::{MusicFile, BrowserItem, FolderEntry, AUDIO_EXTENSIONS};

pub fn collect_dir(
    dir: &Path,
    depth: usize,
    old_items: &[BrowserItem],
    out: &mut Vec<BrowserItem>,
) -> anyhow::Result<()> {
    let mut dirs: Vec<(String, PathBuf)> = Vec::new();
    let mut files: Vec<MusicFile> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') { continue; }
            if p.is_dir() { dirs.push((name, p)); }
            else if is_audio_file(&p) { files.push(MusicFile { name, path: p }); }
        }
    }
    dirs.sort_by_key(|a| a.0.to_lowercase());
    files.sort_by_key(|a| a.name.to_lowercase());
    for (name, path) in dirs {
        let was_expanded = old_items.iter().any(|it| {
            if let BrowserItem::Folder(f) = it { f.path == path && f.expanded } else { false }
        });
        let file_count = count_audio_files(&path);
        out.push(BrowserItem::Folder(FolderEntry {
            name: name.clone(), path: path.clone(), depth,
            expanded: was_expanded, file_count,
        }));
        if was_expanded { collect_dir(&path, depth + 1, old_items, out)?; }
    }
    for f in files { out.push(BrowserItem::File(f, depth)); }
    Ok(())
}

fn count_audio_files(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .map(|entries| entries.flatten().filter(|e| is_audio_file(&e.path())).count())
        .unwrap_or(0)
}

pub fn collect_all_audio(dir: &Path) -> Vec<MusicFile> {
    let mut files = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        let mut dirs = Vec::new();
        for entry in entries.flatten() {
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') { continue; }
            if p.is_dir() { dirs.push(p); }
            else if is_audio_file(&p) { files.push(MusicFile { name, path: p }); }
        }
        files.sort_by_key(|a| a.name.to_lowercase());
        dirs.sort();
        for d in dirs { files.extend(collect_all_audio(&d)); }
    }
    files
}

pub fn is_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| AUDIO_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn dirs_from_home(subdir: &str) -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    if subdir.is_empty() { PathBuf::from(home) } else { PathBuf::from(home).join(subdir) }
}
