pub mod model;

pub use model::PlaylistManager;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::queue::QueueEntry;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);
    struct TempGuard(std::path::PathBuf);
    impl Drop for TempGuard { fn drop(&mut self) { fs::remove_dir_all(&self.0).ok(); } }

    fn temp_manager() -> (PlaylistManager, TempGuard) {
        let count = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("tmusic10_test_playlist_{}", count));
        fs::create_dir_all(&dir).unwrap();
        (PlaylistManager::new_with_dir(dir.clone()), TempGuard(dir))
    }

    fn dummy_entry(path: &std::path::Path, name: &str) -> QueueEntry {
        QueueEntry { name: name.to_string(), path: path.to_path_buf(), duration: None }
    }

    #[test]
    fn test_save_and_list() {
        let (pm, _dir) = temp_manager();
        let file = std::env::temp_dir().join("test_save_playlist_file.txt");
        fs::write(&file, "dummy").ok();
        pm.save("test_playlist", &[dummy_entry(&file, "Test Song")]).unwrap();
        let playlists = pm.list_playlists().unwrap();
        assert!(playlists.contains(&"test_playlist".to_string()));
        fs::remove_file(&file).ok();
    }

    #[test]
    fn test_list_empty() {
        let (pm, _dir) = temp_manager();
        assert!(pm.list_playlists().unwrap().is_empty());
    }

    #[test]
    fn test_save_and_delete() {
        let (pm, _dir) = temp_manager();
        let file = std::env::temp_dir().join("test_delete_playlist_file.txt");
        fs::write(&file, "dummy").ok();
        pm.save("to_delete", &[dummy_entry(&file, "Song")]).unwrap();
        assert!(pm.list_playlists().unwrap().contains(&"to_delete".to_string()));
        pm.delete("to_delete").unwrap();
        assert!(!pm.list_playlists().unwrap().contains(&"to_delete".to_string()));
        fs::remove_file(&file).ok();
    }

    #[test]
    fn test_delete_not_found() { assert!(temp_manager().0.delete("nonexistent").is_err()); }
    #[test]
    fn test_load_not_found() { assert!(temp_manager().0.load("nonexistent").is_err()); }

    #[test]
    fn test_save_and_load() {
        let (pm, _dir) = temp_manager();
        let file = std::env::temp_dir().join("test_load_playlist_file.txt");
        fs::write(&file, "real content").ok();
        pm.save("load_test", &[dummy_entry(&file, "Real Song")]).unwrap();
        let loaded = pm.load("load_test").unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].name, "Real Song");
        assert_eq!(loaded[0].path, file);
        fs::remove_file(&file).ok();
    }

    #[test]
    fn test_save_multiple_and_list_sorted() {
        let (pm, _dir) = temp_manager();
        let file = std::env::temp_dir().join("test_multi_file.txt");
        fs::write(&file, "dummy").ok();
        let entries = vec![dummy_entry(&file, "Song")];
        pm.save("z_last", &entries).unwrap();
        pm.save("a_first", &entries).unwrap();
        pm.save("m_middle", &entries).unwrap();
        assert_eq!(pm.list_playlists().unwrap(), vec!["a_first", "m_middle", "z_last"]);
        pm.delete("a_first").unwrap(); pm.delete("m_middle").unwrap(); pm.delete("z_last").unwrap();
        fs::remove_file(&file).ok();
    }

    #[test]
    fn test_load_skips_missing_files() {
        let (pm, _dir) = temp_manager();
        let bad = std::env::temp_dir().join("nonexistent_file_xyz.mp3");
        pm.save("partial", &[dummy_entry(&bad, "Ghost")]).unwrap();
        assert!(pm.load("partial").unwrap().is_empty());
    }
}
