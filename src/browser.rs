use std::path::{Path, PathBuf};
use anyhow::Result;

pub const AUDIO_EXTENSIONS: &[&str] = &["mp3", "flac", "wav", "ogg", "m4a"];

#[derive(Debug, Clone)]
pub struct MusicFile {
    pub name: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct FolderEntry {
    pub name:     String,
    pub path:     PathBuf,
    pub depth:    usize,
    pub expanded: bool,
    pub file_count: usize,
}

/// Flat view item for the browser list
#[derive(Debug, Clone)]
pub enum BrowserItem {
    Folder(FolderEntry),
    File(MusicFile, usize), // (file, depth)
}

impl BrowserItem {
    pub fn depth(&self) -> usize {
        match self {
            BrowserItem::Folder(f) => f.depth,
            BrowserItem::File(_, d) => *d,
        }
    }
}

pub struct Browser {
    pub root:          PathBuf,
    pub items:         Vec<BrowserItem>, // flat expanded view
    pub selected:      usize,
}

impl Browser {
    pub fn new() -> Result<Self> {
        let root = dirs_from_home("Music");
        let mut b = Browser {
            root:     root.clone(),
            items:    Vec::new(),
            selected: 0,
        };
        b.rebuild()?;
        Ok(b)
    }

    /// Rebuild the flat item list from scratch based on expanded state
    pub fn rebuild(&mut self) -> Result<()> {
        let mut items = Vec::new();
        // Load root-level items
        collect_dir(&self.root, 0, &self.items, &mut items)?;
        self.items = items;
        // Clamp selection
        if !self.items.is_empty() && self.selected >= self.items.len() {
            self.selected = self.items.len() - 1;
        }
        Ok(())
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 { self.selected -= 1; }
    }

    pub fn move_down(&mut self) {
        if self.selected + 1 < self.items.len() {
            self.selected += 1;
        }
    }

    /// Enter/toggle folder, or return selected file
    pub fn enter(&mut self) -> Result<Option<MusicFile>> {
        if self.items.is_empty() { return Ok(None); }
        match self.items[self.selected].clone() {
            BrowserItem::Folder(ref f) => {
                let was_expanded = f.expanded;
                // Toggle expanded state
                if let BrowserItem::Folder(ref mut folder) = self.items[self.selected] {
                    folder.expanded = !was_expanded;
                }
                self.rebuild()?;
                Ok(None)
            }
            BrowserItem::File(f, _) => Ok(Some(f)),
        }
    }

    /// Collapse parent or go to parent folder item
    pub fn go_back(&mut self) -> Result<()> {
        if self.items.is_empty() { return Ok(()); }
        let cur_depth = self.items[self.selected].depth();
        if cur_depth == 0 { return Ok(()); }
        // Find nearest parent folder above current selection
        let target_depth = cur_depth - 1;
        for i in (0..self.selected).rev() {
            if let BrowserItem::Folder(ref f) = self.items[i] {
                if f.depth == target_depth {
                    self.selected = i;
                    // Collapse it
                    if let BrowserItem::Folder(ref mut folder) = self.items[self.selected] {
                        folder.expanded = false;
                    }
                    self.rebuild()?;
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    /// All files under a folder (including subfolders recursively)
    pub fn all_files_in_selected_folder(&self) -> Vec<MusicFile> {
        if self.items.is_empty() { return vec![]; }
        let (path, _depth) = match &self.items[self.selected] {
            BrowserItem::Folder(f) => (f.path.clone(), f.depth),
            BrowserItem::File(f, _) => return vec![f.clone()],
        };
        collect_all_audio(&path)
    }
}

fn collect_dir(
    dir: &Path,
    depth: usize,
    old_items: &[BrowserItem],
    out: &mut Vec<BrowserItem>,
) -> Result<()> {
    let mut dirs: Vec<(String, PathBuf)> = Vec::new();
    let mut files: Vec<MusicFile> = Vec::new();

    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') { continue; }
            if p.is_dir() {
                dirs.push((name, p));
            } else if is_audio_file(&p) {
                files.push(MusicFile { name, path: p });
            }
        }
    }

    dirs.sort_by_key(|a| a.0.to_lowercase());
    files.sort_by_key(|a| a.name.to_lowercase());

    for (name, path) in dirs {
        // Check if this folder was previously expanded
        let was_expanded = old_items.iter().any(|it| {
            if let BrowserItem::Folder(f) = it {
                f.path == path && f.expanded
            } else { false }
        });

        let file_count = count_audio_files(&path);

        out.push(BrowserItem::Folder(FolderEntry {
            name: name.clone(),
            path: path.clone(),
            depth,
            expanded: was_expanded,
            file_count,
        }));

        if was_expanded {
            collect_dir(&path, depth + 1, old_items, out)?;
        }
    }

    // Files only shown at root level OR when inside an opened folder
    // At depth 0, only show files if root itself has audio files (flat layout)
    for f in files {
        out.push(BrowserItem::File(f, depth));
    }

    Ok(())
}

fn count_audio_files(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .map(|entries| entries.flatten().filter(|e| is_audio_file(&e.path())).count())
        .unwrap_or(0)
}

fn collect_all_audio(dir: &Path) -> Vec<MusicFile> {
    let mut files = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        let mut dirs = Vec::new();
        let mut local = Vec::new();
        for entry in entries.flatten() {
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') { continue; }
            if p.is_dir() { dirs.push(p); }
            else if is_audio_file(&p) { local.push(MusicFile { name, path: p }); }
        }
        local.sort_by_key(|a| a.name.to_lowercase());
        dirs.sort();
        files.extend(local);
        for d in dirs {
            files.extend(collect_all_audio(&d));
        }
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
    if subdir.is_empty() {
        PathBuf::from(home)
    } else {
        PathBuf::from(home).join(subdir)
    }
}
