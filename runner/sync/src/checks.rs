pub fn semaphore(initial: i32, maximum: i32) {
    assert!(maximum > 0 && (0..=maximum).contains(&initial));
}

pub fn distinct(handles: &[usize]) {
    assert!((1..=64).contains(&handles.len()));
    for (i, h) in handles.iter().enumerate() {
        assert!(!handles[..i].contains(h));
    }
}

pub fn available(active: u32, maximum: u32) {
    assert!((1..=64).contains(&maximum) && (1..=maximum).contains(&active));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preconditions() {
        semaphore(0, 1);
        semaphore(i32::MAX, i32::MAX);
        distinct(&(1..=64).collect::<Vec<_>>());
        available(64, 64);
        for (n, limit) in [(-1, 2), (0, 0), (3, 2)] {
            assert!(std::panic::catch_unwind(|| semaphore(n, limit)).is_err());
        }
        for h in [vec![], vec![1, 2, 1], (1..=65).collect::<Vec<_>>()] {
            assert!(std::panic::catch_unwind(|| distinct(&h)).is_err());
        }
        for (n, limit) in [(0, 1), (2, 1), (65, 65)] {
            assert!(std::panic::catch_unwind(|| available(n, limit)).is_err());
        }
    }
}
