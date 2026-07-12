use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub enum RepeatMode {
    Off,
    One,
    All,
}

impl RepeatMode {
    pub fn next(&self) -> Self {
        match self {
            RepeatMode::Off => RepeatMode::All,
            RepeatMode::All => RepeatMode::One,
            RepeatMode::One => RepeatMode::Off,
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            RepeatMode::Off => "  ",
            RepeatMode::All => "🔁",
            RepeatMode::One => "🔂",
        }
    }
}

#[derive(Debug, Clone)]
pub struct QueueEntry {
    pub name:     String,
    pub path:     PathBuf,
    pub duration: Option<Duration>,
}

pub struct Queue {
    pub entries:        Vec<QueueEntry>,
    pub selected_index: usize,
    pub play_order:     Vec<usize>,
    pub play_pos:       usize,
    pub shuffle:        bool,
    pub repeat:         RepeatMode,
}

impl Queue {
    pub fn new() -> Self {
        Queue {
            entries:        Vec::new(),
            selected_index: 0,
            play_order:     Vec::new(),
            play_pos:       0,
            shuffle:        false,
            repeat:         RepeatMode::Off,
        }
    }

    pub fn add_with_duration(&mut self, name: String, path: PathBuf, duration: Option<Duration>) {
        let idx = self.entries.len();
        self.entries.push(QueueEntry { name, path, duration });
        if self.shuffle {
            let insert_at = if self.play_pos < self.play_order.len() {
                self.play_pos + 1 + (idx % (self.play_order.len() - self.play_pos).max(1))
            } else {
                self.play_order.len()
            };
            self.play_order.insert(insert_at.min(self.play_order.len()), idx);
        } else {
            self.play_order.push(idx);
        }
    }

    pub fn add_many_with_duration(&mut self, entries: Vec<(String, PathBuf, Option<Duration>)>) {
        for (name, path, duration) in entries {
            self.add_with_duration(name, path, duration);
        }
        if self.shuffle {
            self.reshuffle();
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.play_order.clear();
        self.play_pos = 0;
        self.selected_index = 0;
    }

    pub fn toggle_shuffle(&mut self) {
        self.shuffle = !self.shuffle;
        if self.shuffle {
            self.reshuffle();
        } else {
            let current_entry_idx = self.play_order.get(self.play_pos).copied();
            self.play_order = (0..self.entries.len()).collect();
            if let Some(idx) = current_entry_idx {
                self.play_pos = self.play_order.iter().position(|&i| i == idx).unwrap_or(0);
            }
        }
    }

    fn reshuffle(&mut self) {
        let current_entry_idx = self.play_order.get(self.play_pos).copied();
        let n = self.entries.len();
        let mut order: Vec<usize> = (0..n).collect();
        let seed = self.entries.first()
            .map(|e| {
                e.path.to_string_lossy().as_bytes().iter()
                    .fold(0usize, |acc, &b| acc.wrapping_mul(31).wrapping_add(b as usize))
            })
            .unwrap_or(42);
        lcg_shuffle(&mut order, seed);
        if let Some(cur) = current_entry_idx {
            if let Some(pos) = order.iter().position(|&i| i == cur) {
                order.swap(0, pos);
                self.play_pos = 0;
            }
        }
        self.play_order = order;
    }

    pub fn cycle_repeat(&mut self) {
        self.repeat = self.repeat.next();
    }

    pub fn move_up(&mut self) {
        if self.selected_index > 0 { self.selected_index -= 1; }
    }

    pub fn move_down(&mut self) {
        if self.selected_index + 1 < self.entries.len() {
            self.selected_index += 1;
        }
    }

    pub fn next(&mut self) -> bool {
        match self.repeat {
            RepeatMode::One => {
                true
            }
            RepeatMode::All => {
                if self.play_order.is_empty() { return false; }
                self.play_pos = (self.play_pos + 1) % self.play_order.len();
                self.selected_index = self.play_order[self.play_pos];
                true
            }
            RepeatMode::Off => {
                if self.play_pos + 1 < self.play_order.len() {
                    self.play_pos += 1;
                    self.selected_index = self.play_order[self.play_pos];
                    return true;
                }
                false
            }
        }
    }

    pub fn prev(&mut self) -> bool {
        match self.repeat {
            RepeatMode::One => {
                true
            }
            RepeatMode::All => {
                if self.play_order.is_empty() { return false; }
                self.play_pos = if self.play_pos == 0 {
                    self.play_order.len() - 1
                } else {
                    self.play_pos - 1
                };
                self.selected_index = self.play_order[self.play_pos];
                true
            }
            RepeatMode::Off => {
                if self.play_pos > 0 {
                    self.play_pos -= 1;
                    self.selected_index = self.play_order[self.play_pos];
                    return true;
                }
                false
            }
        }
    }

    pub fn remove_at(&mut self, entry_idx: usize) {
        if entry_idx >= self.entries.len() { return; }
        self.entries.remove(entry_idx);
        self.play_order.retain(|&i| i != entry_idx);
        self.play_order = self.play_order.iter().map(|&i| {
            if i > entry_idx { i - 1 } else { i }
        }).collect();
        if self.play_pos >= self.play_order.len() && self.play_pos > 0 {
            self.play_pos = self.play_order.len().saturating_sub(1);
        }
        if self.selected_index >= self.entries.len() && self.selected_index > 0 {
            self.selected_index = self.entries.len().saturating_sub(1);
        }
        if let Some(&idx) = self.play_order.get(self.play_pos) {
            self.selected_index = idx;
        }
    }

    pub fn remove_selected(&mut self) {
        self.remove_at(self.selected_index);
    }

    pub fn current_entry(&self) -> Option<&QueueEntry> {
        let idx = self.play_order.get(self.play_pos)?;
        self.entries.get(*idx)
    }

    pub fn current_entry_index(&self) -> Option<usize> {
        self.play_order.get(self.play_pos).copied()
    }

    pub fn selected_entry(&self) -> Option<&QueueEntry> {
        self.entries.get(self.selected_index)
    }

    pub fn jump_to_selected(&mut self) {
        if let Some(pos) = self.play_order.iter().position(|&i| i == self.selected_index) {
            self.play_pos = pos;
        }
    }

    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }

    pub fn total_duration(&self) -> Duration {
        let total_secs: u64 = self.entries.iter()
            .filter_map(|e| e.duration)
            .map(|d| d.as_secs())
            .sum();
        Duration::from_secs(total_secs)
    }

    pub fn format_total_duration(&self) -> String {
        let total = self.total_duration();
        let secs = total.as_secs();
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        let s = secs % 60;
        if h > 0 {
            format!("{}h {:02}m {:02}s", h, m, s)
        } else if m > 0 {
            format!("{}m {:02}s", m, s)
        } else {
            format!("{}s", s)
        }
    }
}

fn lcg_shuffle(v: &mut [usize], seed: usize) {
    let n = v.len();
    if n <= 1 { return; }
    let mut state = seed.wrapping_add(1);
    for i in (1..n).rev() {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let j = state % (i + 1);
        v.swap(i, j);
    }
}
