//! All scenarios use ordinary process-owned memory. None opens a system
//! object or changes a descriptor attached to a live Windows resource.
use crate::model::{mask, runs, valid_find};
use std::collections::BTreeMap;
use windows::Wdk::{Storage::FileSystem as fs, System::SystemServices as sys};
use windows::Win32::Foundation::*;

type Calls = BTreeMap<&'static str, u64>;

// Tie the evidence key directly to each call. If any assertion fails, main
// never writes the report. Setup and cleanup calls remain outside the ledger.
macro_rules! id {
    (fs, $name:ident) => {
        concat!("windows::Wdk::Storage::FileSystem::", stringify!($name))
    };
    (sys, $name:ident) => {
        concat!("windows::Wdk::System::SystemServices::", stringify!($name))
    };
}

macro_rules! call {
    ($counts:ident, $module:ident::$name:ident($($arg:expr),* $(,)?)) => {{
        let value = unsafe { $module::$name($($arg),*) };
        *$counts.entry(id!($module, $name)).or_default() += 1;
        value
    }};
}

mod security;
mod strings;

pub(super) fn exercise() -> Calls {
    let mut counts = Calls::new();
    scalars(&mut counts);
    bitmap(&mut counts);
    strings::exercise(&mut counts);
    security::exercise(&mut counts);
    translations(&mut counts);
    counts
}

fn scalars(c: &mut Calls) {
    for word in 0..=u16::MAX {
        let v = u64::from(word);
        for bits in [v, v << 24, v << 48, !(v << 24)] {
            let least = if bits == 0 {
                -1
            } else {
                bits.trailing_zeros() as i8
            };
            let most = if bits == 0 {
                -1
            } else {
                63 - bits.leading_zeros() as i8
            };
            assert_eq!(call!(c, sys::RtlFindLeastSignificantBit(bits)), least);
            assert_eq!(call!(c, sys::RtlFindMostSignificantBit(bits)), most);
            let native = bits as usize;
            assert_eq!(
                call!(c, sys::RtlNumberOfSetBitsUlongPtr(native)),
                native.count_ones()
            );
        }
    }
    for mask in [0, 1, 2, 3, 0x7fff, u64::MAX] {
        let selected = call!(c, sys::RtlGetEnabledExtendedFeatures(mask));
        assert_eq!(selected & !mask, 0);
    }
    for seconds in [0, 1, 86400, 315532800, i32::MAX as u32, 1 << 31, u32::MAX] {
        let ticks = |epoch| (i64::from(seconds) + epoch) * 10_000_000;
        assert_eq!(
            call!(c, fs::RtlSecondsSince1970ToTime(seconds)),
            ticks(11_644_473_600)
        );
        assert_eq!(
            call!(c, fs::RtlSecondsSince1980ToTime(seconds)),
            ticks(11_960_006_400)
        );
    }
    for mut seed in [0, 1, 42, 0x7fffffff, u32::MAX] {
        // Keep witnesses to the removed signed bound. Neither generator
        // promises a deterministic sequence across processes or versions.
        for _ in 0..32 {
            let before = seed;
            let value = call!(c, fs::RtlRandom(&mut seed));
            if value >= i32::MAX as u32 {
                println!(
                    "RtlRandom input {before:#010x}, result {value:#010x}, new seed {seed:#010x}"
                );
            }
            let before = seed;
            let value = call!(c, fs::RtlRandomEx(&mut seed));
            if value >= i32::MAX as u32 {
                println!(
                    "RtlRandomEx input {before:#010x}, result {value:#010x}, new seed {seed:#010x}"
                );
            }
        }
    }
    for pattern in [0u32, u32::MAX, 0x10203040] {
        for prefix in 0..=16 {
            let mut words = [pattern; 16];
            words[prefix..].fill(!pattern);
            let start = words.as_ptr().cast();
            let bytes = size_of_val(&words);
            assert_eq!(
                call!(c, fs::RtlCompareMemoryUlong(start, bytes, pattern)),
                4 * prefix
            );
        }
    }
}

fn bitmap(c: &mut Calls) {
    for bits in [
        0u64,
        u64::MAX,
        0xaaaaaaaaaaaaaaaa,
        0x123456789abcdef0,
        0xffff00000000ffff,
        0x8000000180000001,
        1,
        1 << 63,
    ] {
        // Use the documented initializer. The first 64 bits belong to RTL.
        // The following two words are canaries. Keep the allocation stable.
        let mut words = [bits, 0x7e57bac0ddba11];
        let mut map = sys::RTL_BITMAP::default();
        let region = words.as_mut_ptr();
        let storage = region.cast::<u32>();
        unsafe { sys::RtlInitializeBitMap(&mut map, Some(storage), Some(64)) };
        assert_eq!((map.Buffer, map.SizeOfBitMap), (storage, 64));
        for start in 0..64 {
            for length in 1..=64 - start {
                let set = (bits & mask(start, length)).count_ones();
                assert_eq!(
                    call!(c, sys::RtlNumberOfSetBitsInRange(&map, start, length)),
                    set
                );
                assert_eq!(
                    call!(c, sys::RtlNumberOfClearBitsInRange(&map, start, length)),
                    length - set
                );
            }
        }
        let expected = runs(!bits);
        for longest in [0, 1] {
            let mut slots = [sys::RTL_BITMAP_RUN::default(); 32];
            let n = call!(c, sys::RtlFindClearRuns(&map, &mut slots, longest)) as usize;
            assert_eq!(n, expected.len());
            let mut actual: Vec<_> = slots[..n]
                .iter()
                .map(|r| (r.StartingIndex, r.NumberOfBits))
                .collect();
            actual.sort_unstable();
            assert_eq!(actual, expected);
        }
        for length in [1, 2, 7, 8, 16, 31, 32, 33, 63, 64] {
            let set = call!(c, sys::RtlFindSetBits(&map, length, 0));
            let clear = call!(c, sys::RtlFindClearBits(&map, length, 0));
            assert!(valid_find(bits, length, set));
            assert!(valid_find(!bits, length, clear));
            assert_eq!(unsafe { region.read() }, bits);
            let changed = |index| {
                if index == u32::MAX {
                    bits
                } else {
                    bits ^ mask(index, length)
                }
            };
            // Several runs can satisfy a request. Validate the returned run
            // and its full post-state for each mutating call independently.
            let removed = call!(c, sys::RtlFindSetBitsAndClear(&map, length, 0));
            assert!(valid_find(bits, length, removed));
            assert_eq!(unsafe { region.read() }, changed(removed));
            unsafe { region.write(bits) };
            let added = call!(c, sys::RtlFindClearBitsAndSet(&map, length, 0));
            assert!(valid_find(!bits, length, added));
            assert_eq!(unsafe { region.read() }, changed(added));
            unsafe { region.write(bits) };
        }
        assert_eq!(words[1], 0x7e57bac0ddba11);
    }
}

fn translations(c: &mut Calls) {
    for (status, error) in [
        (STATUS_SUCCESS, NO_ERROR),
        (STATUS_PENDING, ERROR_IO_PENDING),
        (STATUS_BUFFER_OVERFLOW, ERROR_MORE_DATA),
        (STATUS_NO_MORE_FILES, ERROR_NO_MORE_FILES),
        (STATUS_UNSUCCESSFUL, ERROR_GEN_FAILURE),
        (STATUS_NOT_IMPLEMENTED, ERROR_INVALID_FUNCTION),
        (STATUS_INVALID_HANDLE, ERROR_INVALID_HANDLE),
        (STATUS_INVALID_PARAMETER, ERROR_INVALID_PARAMETER),
        (STATUS_NO_SUCH_FILE, ERROR_FILE_NOT_FOUND),
        (STATUS_END_OF_FILE, ERROR_HANDLE_EOF),
        (STATUS_NO_MEMORY, ERROR_NOT_ENOUGH_MEMORY),
        (STATUS_ACCESS_DENIED, ERROR_ACCESS_DENIED),
        (STATUS_PRIVILEGE_NOT_HELD, ERROR_PRIVILEGE_NOT_HELD),
        (STATUS_BUFFER_TOO_SMALL, ERROR_INSUFFICIENT_BUFFER),
        (STATUS_OBJECT_NAME_NOT_FOUND, ERROR_FILE_NOT_FOUND),
        (STATUS_OBJECT_NAME_COLLISION, ERROR_ALREADY_EXISTS),
        (STATUS_OBJECT_PATH_NOT_FOUND, ERROR_PATH_NOT_FOUND),
        (STATUS_SHARING_VIOLATION, ERROR_SHARING_VIOLATION),
        (STATUS_DISK_FULL, ERROR_DISK_FULL),
        (STATUS_FILE_LOCK_CONFLICT, ERROR_LOCK_VIOLATION),
        (STATUS_NOT_SUPPORTED, ERROR_NOT_SUPPORTED),
        (STATUS_PIPE_BROKEN, ERROR_BROKEN_PIPE),
        (STATUS_DIRECTORY_NOT_EMPTY, ERROR_DIR_NOT_EMPTY),
        (STATUS_CANCELLED, ERROR_OPERATION_ABORTED),
    ] {
        assert_eq!(
            call!(c, fs::RtlNtStatusToDosErrorNoTeb(status)),
            error.0,
            "{status:?}"
        );
    }
}
