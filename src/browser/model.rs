use std::path::PathBuf;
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

#[derive(Debug, Clone)]
pub enum BrowserItem {
    Folder(FolderEntry),
    File(MusicFile, usize),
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
    pub root:     PathBuf,
    pub items:    Vec<BrowserItem>,
    pub selected: usize,
}

impl Browser {
    pub fn new() -> Result<Self> {
        let root = crate::browser::service::dirs_from_home("Music");
        let mut b = Browser { root: root.clone(), items: Vec::new(), selected: 0 };
        b.rebuild()?;
        Ok(b)
    }

    pub fn rebuild(&mut self) -> Result<()> {
        let mut items = Vec::new();
        crate::browser::service::collect_dir(&self.root, 0, &self.items, &mut items)?;
        self.items = items;
        if !self.items.is_empty() && self.selected >= self.items.len() {
            self.selected = self.items.len() - 1;
        }
        Ok(())
    }

    pub fn move_up(&mut self) { if self.selected > 0 { self.selected -= 1; } }

    pub fn move_down(&mut self) {
        if self.selected + 1 < self.items.len() { self.selected += 1; }
    }

    pub fn enter(&mut self) -> Result<Option<MusicFile>> {
        if self.items.is_empty() { return Ok(None); }
        match self.items[self.selected].clone() {
            BrowserItem::Folder(ref f) => {
                let was_expanded = f.expanded;
                if let BrowserItem::Folder(ref mut folder) = self.items[self.selected] {
                    folder.expanded = !was_expanded;
                }
                self.rebuild()?;
                Ok(None)
            }
            BrowserItem::File(f, _) => Ok(Some(f)),
        }
    }

    pub fn go_back(&mut self) -> Result<()> {
        if self.items.is_empty() { return Ok(()); }
        let cur_depth = self.items[self.selected].depth();
        if cur_depth == 0 { return Ok(()); }
        let target_depth = cur_depth - 1;
        for i in (0..self.selected).rev() {
            if let BrowserItem::Folder(ref f) = self.items[i] {
                if f.depth == target_depth {
                    self.selected = i;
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

    pub fn all_files_in_selected_folder(&self) -> Vec<MusicFile> {
        if self.items.is_empty() { return vec![]; }
        let (path, _depth) = match &self.items[self.selected] {
            BrowserItem::Folder(f) => (f.path.clone(), f.depth),
            BrowserItem::File(f, _) => return vec![f.clone()],
        };
        crate::browser::service::collect_all_audio(&path)
    }
}
