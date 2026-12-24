//! Native observations for the explicit-length, strict UTF-8 conversion contract.
#![cfg(windows)]

use crate::Observation;
use windows::Win32::Foundation::GetLastError;
use windows::Win32::Globalization::{CP_UTF8, MB_ERR_INVALID_CHARS, MultiByteToWideChar};

const _: () = assert!(CP_UTF8 == 65001 && MB_ERR_INVALID_CHARS.0 == 8);

/// Keep the entire initialized output allocation, including on failure. The
/// contract checker decides which prefix is meaningful after validating result.
///
/// # Panics
/// Panics on empty input, a byte count that does not fit in a Win32 signed
/// length, or a requested output capacity above 1024 UTF-16 code units.
pub fn observe(input: &str, capacity: Option<usize>) -> Observation {
    assert!(!input.is_empty(), "expected nonempty UTF-8 input");
    assert!(
        input.len() <= i32::MAX as usize,
        "input exceeds Win32 byte count"
    );
    let units = capacity.unwrap_or(0);
    assert!(units <= 1024, "output exceeds test capacity");

    let mut buffer = vec![0xA5A5_u16; units];
    // Keep None and Some(&mut []) distinct to exercise both size query paths.
    let destination = capacity.map(|_| buffer.as_mut_slice());
    // SAFETY: input is live, nonempty UTF-8 with an explicit byte count. The
    // distinct output allocation is writable for its entire declared length.
    // Both lengths fit in i32. A zero capacity requests only the required size.
    let result = unsafe {
        MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, input.as_bytes(), destination)
    };
    let last_error = if result == 0 {
        // SAFETY: read the calling thread's error before any other Win32 call.
        Some(unsafe { GetLastError() }.0)
    } else {
        None
    };
    Observation {
        result,
        last_error,
        buffer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;

    #[test]
    fn both_zero_capacity_queries_count_utf16_units() {
        for capacity in [None, Some(0)] {
            let observed = observe("a\u{1F600}", capacity);
            assert_eq!(observed.result, 3);
            assert_eq!(observed.last_error, None);
            assert!(observed.buffer.is_empty());
        }
    }

    #[test]
    fn explicit_length_includes_data_after_embedded_nul() {
        let input = "a\0\u{1F600}";
        for units in [4, 1024] {
            let observed = observe(input, Some(units));
            assert_eq!(observed.result, 4);
            assert_eq!(observed.last_error, None);
            assert_eq!(observed.buffer.len(), units);
            assert_eq!(&observed.buffer[..4], &[0x61, 0, 0xD83D, 0xDE00]);
        }
    }

    #[test]
    fn insufficient_capacity_preserves_the_error_and_allocation() {
        let observed = observe("\u{1F600}", Some(1));
        assert_eq!(observed.result, 0);
        assert_eq!(observed.last_error, Some(ERROR_INSUFFICIENT_BUFFER.0));
        assert_eq!(observed.buffer.len(), 1);
    }
}
