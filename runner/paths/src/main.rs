//! Owned, process-local file system scenarios.

#[cfg(windows)]
mod native;

#[cfg(windows)]
fn main() {
    native::exercise();
}

#[cfg(not(windows))]
fn main() {
    panic!("native path tests require Windows");
}

// A successful path count excludes the NUL. Keep the required-size
// indication separate so uninitialized output is never interpreted as text.
#[cfg(any(test, windows))]
fn path<T: Copy + Eq + From<u8>>(output: &[T], count: u32) -> Option<&[T]> {
    let count = count as usize;
    let zero = T::from(0);
    if count == 0
        || count >= output.len()
        || output[count] != zero
        || output[..count].contains(&zero)
    {
        return None;
    }
    Some(&output[..count])
}

#[cfg(any(test, windows))]
fn live(raw: usize) -> bool {
    raw != 0 && raw != usize::MAX
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_boundaries() {
        for size in [0, 1, 3, 4, u32::MAX] {
            assert!(path(&[65u8, 66, 0], size).is_none());
        }
        assert!(path(&[65u16, 0, 66, 0], 3).is_none());
        assert_eq!(path(&[65u16, 66, 0], 2), Some(&[65u16, 66][..]));
    }
    #[test]
    fn handle_sentinels() {
        assert!(!live(0));
        assert!(!live(usize::MAX));
        assert!(live(1));
    }
}
