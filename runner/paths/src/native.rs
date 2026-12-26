use super::{live, path};
use std::fs;
use windows::{
    Win32::{
        Foundation::{CloseHandle, FILETIME, GENERIC_READ, HANDLE},
        Storage::FileSystem::*,
    },
    core::{PCSTR, PCWSTR, PWSTR, Result, s, w},
};

// SAFETY: all input names are terminated static literals, output pointers
// point to fresh writable structures of the selected type, and live handles
// are retained until their final use. No callback or deferred I/O uses them.
macro_rules! call {
    ($name:ident($($arg:expr),* $(,)?)) => {{
        let answer = unsafe { $name($($arg),*) };
        println!("PATH\t{}", stringify!($name));
        answer
    }};
}

type Closer = unsafe fn(HANDLE) -> Result<()>;
struct Owned(HANDLE, Closer);
impl Owned {
    fn new(result: Result<HANDLE>, close: Closer) -> Self {
        let handle = result.expect("opening owned fixture");
        assert!(live(handle.0 as usize));
        Self(handle, close)
    }
}
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: each successful opener is paired with its unique matching
        // close operation. No ownership was transferred to any borrower.
        let result = unsafe { (self.1)(self.0) };
        if !std::thread::panicking() {
            result.expect("closing fixture handle");
        }
    }
}

const A: PCSTR = s!("TEST.DAT");
const W: PCWSTR = w!("TEST.DAT");
const SHARE: FILE_SHARE_MODE = FILE_SHARE_READ;

fn attributes() {
    let a = call!(GetFileAttributesA(A));
    let w = call!(GetFileAttributesW(W));
    assert_eq!(a, w);
    assert_ne!(a, INVALID_FILE_ATTRIBUTES);
    assert_eq!(a & FILE_ATTRIBUTE_DIRECTORY.0, 0);
    assert!(a == FILE_ATTRIBUTE_NORMAL.0 || a & FILE_ATTRIBUTE_NORMAL.0 == 0);
    let directory = call!(GetFileAttributesW(w!(".")));
    assert_ne!(directory, INVALID_FILE_ATTRIBUTES);
    assert_ne!(directory & FILE_ATTRIBUTE_DIRECTORY.0, 0);
    assert_eq!(directory & FILE_ATTRIBUTE_NORMAL.0, 0);
    let older = FILETIME {
        dwLowDateTime: u32::MAX,
        dwHighDateTime: 0,
    };
    let newer = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 1,
    };
    assert_eq!(call!(CompareFileTime(&older, &older)), 0);
    assert_eq!(call!(CompareFileTime(&older, &newer)), -1);
    assert_eq!(call!(CompareFileTime(&newer, &older)), 1);
}

fn find() {
    let mut a = WIN32_FIND_DATAA::default();
    let mut w = WIN32_FIND_DATAW::default();
    let _a = Owned::new(call!(FindFirstFileA(A, &mut a)), FindClose);
    let _w = Owned::new(call!(FindFirstFileW(W, &mut w)), FindClose);
    assert_eq!(a.nFileSizeLow, 4);
    assert_eq!(w.nFileSizeLow, 4);
    assert_eq!(a.dwFileAttributes, w.dwFileAttributes);
    let mut a = WIN32_FIND_DATAA::default();
    let mut w = WIN32_FIND_DATAW::default();
    let _ex_a = Owned::new(
        call!(FindFirstFileExA(
            A,
            FindExInfoStandard,
            (&raw mut a).cast(),
            FindExSearchNameMatch,
            None,
            FIND_FIRST_EX_FLAGS(0)
        )),
        FindClose,
    );
    let _ex_w = Owned::new(
        call!(FindFirstFileExW(
            W,
            FindExInfoBasic,
            (&raw mut w).cast(),
            FindExSearchNameMatch,
            None,
            FIND_FIRST_EX_FLAGS(0)
        )),
        FindClose,
    );
    assert_eq!(a.nFileSizeLow, 4);
    assert_eq!(w.nFileSizeLow, 4);

    let mut name = vec![0xccu16; 32768];
    let mut capacity = name.len() as u32;
    let _link = Owned::new(
        call!(FindFirstFileNameW(
            W,
            0,
            &mut capacity,
            PWSTR(name.as_mut_ptr())
        )),
        FindClose,
    );
    let nul = name.iter().position(|&x| x == 0).unwrap();
    assert!(name[..nul].ends_with(&wide_name()));
    let mut stream = WIN32_FIND_STREAM_DATA::default();
    let _stream = Owned::new(
        call!(FindFirstStreamW(
            W,
            FindStreamInfoStandard,
            (&raw mut stream).cast(),
            None
        )),
        FindClose,
    );
    assert_eq!(stream.StreamSize, 4);
}

fn wide_name() -> Vec<u16> {
    "TEST.DAT".encode_utf16().collect()
}

fn names<T: Copy + Eq + From<u8>>(
    label: &str,
    suffix: &[T],
    mut query: impl FnMut(&mut [T]) -> u32,
) {
    let mut buf = vec![T::from(0xcc); 4098];
    let count = query(&mut buf[1..4097]);
    assert!(buf[0] == T::from(0xcc) && buf[4097] == T::from(0xcc));
    let result = path(&buf[1..4097], count)
        .unwrap_or_else(|| panic!("{label}: invalid count or termination ({count})"));
    assert!(result.ends_with(suffix), "{label}: incorrect suffix");
}

fn paths(file: HANDLE) {
    let ascii = b"TEST.DAT";
    let wide = wide_name();
    let flags = GETFINALPATHNAMEBYHANDLE_FLAGS(FILE_NAME_OPENED.0 | VOLUME_NAME_NONE.0);
    names("final A", ascii, |out| {
        call!(GetFinalPathNameByHandleA(file, out, flags))
    });
    names("final W", &wide, |out| {
        call!(GetFinalPathNameByHandleW(file, out, flags))
    });
    names("full A", ascii, |out| {
        call!(GetFullPathNameA(A, Some(out), None))
    });
    names("full W", &wide, |out| {
        call!(GetFullPathNameW(W, Some(out), None))
    });
    names("long A", ascii, |out| call!(GetLongPathNameA(A, Some(out))));
    names("long W", &wide, |out| call!(GetLongPathNameW(W, Some(out))));
    // An existing 8.3 name does not require the system to generate aliases.
    names("short A", ascii, |out| {
        call!(GetShortPathNameA(A, Some(out)))
    });
    names("short W", &wide, |out| {
        call!(GetShortPathNameW(W, Some(out)))
    });
    names("search A", ascii, |out| {
        call!(SearchPathA(s!("."), A, PCSTR::null(), Some(out), None))
    });
    names("search W", &wide, |out| {
        call!(SearchPathW(w!("."), W, PCWSTR::null(), Some(out), None))
    });
    names("temp A", &[92u8], |out| call!(GetTempPathA(Some(out))));
    names("temp2 A", &[92u8], |out| call!(GetTempPath2A(Some(out))));
    names("temp2 W", &[92u16], |out| call!(GetTempPath2W(Some(out))));

    let mut tiny = [0xccu16; 1];
    let needed = call!(GetFullPathNameW(W, Some(&mut tiny), None));
    assert!(needed > tiny.len() as u32);
    let mut exact = vec![0xccu16; usize::try_from(needed.min(4096)).unwrap()];
    let count = call!(GetFullPathNameW(W, Some(&mut exact), None));
    assert_eq!(count.checked_add(1), Some(needed));
    assert!(path(&exact, count).unwrap().ends_with(&wide));
}

fn lifecycle() {
    // Notification APIs require the full directory path.
    let mut dir_a = [0u8; 4096];
    let mut dir_w = [0u16; 4096];
    let n = call!(GetFullPathNameA(s!("."), Some(&mut dir_a), None));
    assert!(path(&dir_a, n).is_some());
    let n = call!(GetFullPathNameW(w!("."), Some(&mut dir_w), None));
    assert!(path(&dir_w, n).is_some());
    let _change_a = Owned::new(
        call!(FindFirstChangeNotificationA(
            PCSTR(dir_a.as_ptr()),
            false,
            FILE_NOTIFY_CHANGE_FILE_NAME
        )),
        FindCloseChangeNotification,
    );
    let _change_w = Owned::new(
        call!(FindFirstChangeNotificationW(
            PCWSTR(dir_w.as_ptr()),
            false,
            FILE_NOTIFY_CHANGE_FILE_NAME
        )),
        FindCloseChangeNotification,
    );
    assert_eq!(call!(GetFileAttributesA(A)), INVALID_FILE_ATTRIBUTES);
    assert_eq!(call!(GetFileAttributesW(W)), INVALID_FILE_ATTRIBUTES);
    assert!(
        call!(CreateFileA(
            A,
            GENERIC_READ.0,
            SHARE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None
        ))
        .is_err()
    );
    let created = Owned::new(
        call!(CreateFileW(
            W,
            GENERIC_READ.0,
            SHARE,
            None,
            CREATE_NEW,
            FILE_ATTRIBUTE_NORMAL,
            None
        )),
        CloseHandle,
    );
    assert_eq!(call!(GetFileType(created.0)), FILE_TYPE_DISK);
    drop(created);
    fs::write("TEST.DAT", b"data").unwrap();
    attributes();
    find();
    let a = Owned::new(
        call!(CreateFileA(
            A,
            GENERIC_READ.0,
            SHARE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None
        )),
        CloseHandle,
    );
    let b = Owned::new(
        call!(CreateFile2(W, GENERIC_READ.0, SHARE, OPEN_EXISTING, None)),
        CloseHandle,
    );
    let reopened = Owned::new(
        call!(ReOpenFile(
            a.0,
            GENERIC_READ.0,
            SHARE,
            FILE_FLAGS_AND_ATTRIBUTES(0)
        )),
        CloseHandle,
    );
    assert_ne!(a.0, reopened.0);
    assert_eq!(call!(GetFileType(reopened.0)), FILE_TYPE_DISK);
    paths(b.0);
    drop(a);
    assert_eq!(call!(GetFileType(reopened.0)), FILE_TYPE_DISK);
    drop(reopened);
    drop(b);
    fs::remove_file("TEST.DAT").unwrap();
    assert_eq!(call!(GetFileAttributesW(W)), INVALID_FILE_ATTRIBUTES);
}

pub fn exercise() {
    let root = std::path::PathBuf::from(std::env::args_os().nth(1).expect("temporary root"));
    let fixture = root.join("fixture");
    // Never use an existing directory. The Python harness owns the root and
    // removes it, including leftovers from failed assertions, on process exit.
    fs::create_dir(&fixture).unwrap();
    std::env::set_current_dir(&fixture).unwrap();
    lifecycle();
    std::env::set_current_dir(&root).unwrap();
    fs::remove_dir(&fixture).unwrap();
}
