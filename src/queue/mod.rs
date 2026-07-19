pub mod model;
pub mod service;

pub use model::{Queue, QueueEntry, RepeatMode};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::queue::service::lcg_shuffle;
    use std::path::PathBuf;
    use std::time::Duration;

    #[test]
    fn test_empty_queue() {
        let q = Queue::new();
        assert!(q.is_empty());
        assert_eq!(q.len(), 0);
        assert!(q.current_entry().is_none());
        assert!(q.current_entry_index().is_none());
    }

    #[test]
    fn test_add_and_len() {
        let mut q = Queue::new();
        q.add_with_duration("a".into(), PathBuf::from("a"), None);
        q.add_with_duration("b".into(), PathBuf::from("b"), None);
        assert_eq!(q.len(), 2);
        assert!(!q.is_empty());
    }

    #[test]
    fn test_next_prev_basic() {
        let mut q = Queue::new();
        q.add_with_duration("a".into(), PathBuf::from("a"), None);
        q.add_with_duration("b".into(), PathBuf::from("b"), None);
        q.add_with_duration("c".into(), PathBuf::from("c"), None);
        assert_eq!(q.current_entry().unwrap().name, "a");
        assert!(q.next()); assert_eq!(q.current_entry().unwrap().name, "b");
        assert!(q.next()); assert_eq!(q.current_entry().unwrap().name, "c");
        assert!(!q.next());
    }

    #[test]
    fn test_prev() {
        let mut q = Queue::new();
        q.add_with_duration("a".into(), PathBuf::from("a"), None);
        q.add_with_duration("b".into(), PathBuf::from("b"), None);
        q.next(); assert_eq!(q.current_entry().unwrap().name, "b");
        assert!(q.prev()); assert_eq!(q.current_entry().unwrap().name, "a");
        assert!(!q.prev());
    }

    #[test]
    fn test_repeat_all_wraps() {
        let mut q = Queue::new();
        q.add_with_duration("a".into(), PathBuf::from("a"), None);
        q.add_with_duration("b".into(), PathBuf::from("b"), None);
        q.repeat = RepeatMode::All;
        assert!(q.next()); assert_eq!(q.current_entry().unwrap().name, "b");
        assert!(q.next()); assert_eq!(q.current_entry().unwrap().name, "a");
    }

    #[test]
    fn test_repeat_one_stays() {
        let mut q = Queue::new();
        q.add_with_duration("a".into(), PathBuf::from("a"), None);
        q.add_with_duration("b".into(), PathBuf::from("b"), None);
        q.repeat = RepeatMode::One;
        assert!(q.next()); assert_eq!(q.current_entry().unwrap().name, "a");
        assert!(q.next()); assert_eq!(q.current_entry().unwrap().name, "a");
    }

    #[test]
    fn test_remove_at() {
        let mut q = Queue::new();
        q.add_with_duration("a".into(), PathBuf::from("a"), None);
        q.add_with_duration("b".into(), PathBuf::from("b"), None);
        q.add_with_duration("c".into(), PathBuf::from("c"), None);
        q.remove_at(1);
        assert_eq!(q.len(), 2);
        assert_eq!(q.entries[0].name, "a");
        assert_eq!(q.entries[1].name, "c");
    }

    #[test]
    fn test_clear() {
        let mut q = Queue::new();
        q.add_with_duration("a".into(), PathBuf::from("a"), None);
        q.add_with_duration("b".into(), PathBuf::from("b"), None);
        q.clear();
        assert!(q.is_empty());
    }

    #[test]
    fn test_toggle_shuffle() {
        let mut q = Queue::new();
        q.add_with_duration("a".into(), PathBuf::from("a"), None);
        q.add_with_duration("b".into(), PathBuf::from("b"), None);
        q.add_with_duration("c".into(), PathBuf::from("c"), None);
        q.toggle_shuffle();
        assert!(q.shuffle);
        assert_eq!(q.play_order[0], 0);
        q.toggle_shuffle();
        assert!(!q.shuffle);
    }

    #[test]
    fn test_jump_to_selected() {
        let mut q = Queue::new();
        q.add_with_duration("a".into(), PathBuf::from("a"), None);
        q.add_with_duration("b".into(), PathBuf::from("b"), None);
        q.add_with_duration("c".into(), PathBuf::from("c"), None);
        q.selected_index = 2;
        q.jump_to_selected();
        assert_eq!(q.current_entry().unwrap().name, "c");
    }

    #[test]
    fn test_move_up_down() {
        let mut q = Queue::new();
        q.add_with_duration("a".into(), PathBuf::from("a"), None);
        q.add_with_duration("b".into(), PathBuf::from("b"), None);
        assert_eq!(q.selected_index, 0);
        q.move_down(); assert_eq!(q.selected_index, 1);
        q.move_up(); assert_eq!(q.selected_index, 0);
    }

    #[test]
    fn test_total_duration() {
        let mut q = Queue::new();
        q.add_with_duration("a".into(), PathBuf::from("a"), Some(Duration::from_secs(60)));
        q.add_with_duration("b".into(), PathBuf::from("b"), Some(Duration::from_secs(120)));
        assert_eq!(q.total_duration(), Duration::from_secs(180));
    }

    #[test]
    fn test_repeat_cycle() {
        let mut q = Queue::new();
        assert_eq!(q.repeat, RepeatMode::Off);
        q.cycle_repeat(); assert_eq!(q.repeat, RepeatMode::All);
        q.cycle_repeat(); assert_eq!(q.repeat, RepeatMode::One);
        q.cycle_repeat(); assert_eq!(q.repeat, RepeatMode::Off);
    }

    #[test]
    fn test_lcg_shuffle_deterministic() {
        let mut v1 = vec![0, 1, 2, 3, 4, 5];
        let mut v2 = v1.clone();
        lcg_shuffle(&mut v1, 42);
        lcg_shuffle(&mut v2, 42);
        assert_eq!(v1, v2);
    }

    #[test]
    fn test_lcg_shuffle_contains_all() {
        let mut v: Vec<usize> = (0..10).collect();
        let original = v.clone();
        lcg_shuffle(&mut v, 12345);
        let mut sorted = v.clone();
        sorted.sort();
        assert_eq!(sorted, original);
    }

    #[test]
    fn test_remove_at_adjusts_play_order() {
        let mut q = Queue::new();
        q.add_with_duration("a".into(), PathBuf::from("a"), None);
        q.add_with_duration("b".into(), PathBuf::from("b"), None);
        q.add_with_duration("c".into(), PathBuf::from("c"), None);
        q.remove_at(1);
        assert_eq!(q.entries.len(), 2);
        assert!(q.play_order.iter().all(|&i| i < 2));
    }
}
