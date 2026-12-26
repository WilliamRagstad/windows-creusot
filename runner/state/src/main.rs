//! Exercise the binding on owned resources only. No raw value from a fuzzer
//! reaches an OS call. A panic or failing Result aborts the whole report.
use std::collections::BTreeMap;
use windows::{
    Wdk::Foundation::{NtClose, NtQueryObject, OBJECT_INFORMATION_CLASS},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{Memory::*, Threading::*, WindowsProgramming::PUBLIC_OBJECT_BASIC_INFORMATION},
    },
    core::{BOOL, Free, HRESULT, NTSTATUS, WIN32_ERROR},
};

type Counts = BTreeMap<&'static str, usize>;

// Count only after the actual call returns. Only publish after all assertions.
macro_rules! observe {
    ($counts:ident, $id:literal, $expr:expr $(,)?) => {{
        let value = $expr;
        *$counts.entry(concat!("windows::", $id)).or_default() += 1;
        value
    }};
}

fn values(c: &mut Counts) {
    for bits in (0..=u16::MAX as u32).flat_map(|x| [x, x << 16, !x]) {
        let n = bits as i32;
        assert_eq!(
            observe!(c, "core::BOOL::as_bool", BOOL(n).as_bool()),
            n != 0
        );
        assert_eq!(
            observe!(c, "core::HRESULT::is_ok", HRESULT(n).is_ok()),
            n >= 0
        );
        assert_eq!(
            observe!(c, "core::HRESULT::is_err", HRESULT(n).is_err()),
            n < 0
        );
        assert_eq!(
            observe!(c, "core::NTSTATUS::is_ok", NTSTATUS(n).is_ok()),
            n >= 0
        );
        assert_eq!(
            observe!(c, "core::NTSTATUS::is_err", NTSTATUS(n).is_err()),
            n < 0
        );
        assert_eq!(
            observe!(c, "core::WIN32_ERROR::is_ok", WIN32_ERROR(bits).is_ok()),
            bits == 0
        );
        assert_eq!(
            observe!(c, "core::WIN32_ERROR::is_err", WIN32_ERROR(bits).is_err()),
            bits != 0
        );
    }
}

// Free discards the closer's status and leaves the wrapper bits unchanged.
// Consume the owned resource here. No follow-up operation may use this handle.
macro_rules! release {
    ($c:ident, $id:literal, $handle:expr) => {{
        let mut h = $handle;
        assert!(!h.is_invalid());
        let before = h.0;
        observe!($c, $id, Free::free(&mut h));
        assert_eq!(h.0, before);
    }};
}

fn events(c: &mut Counts) -> windows::core::Result<()> {
    // SAFETY: private unnamed events, no concurrent writers or outstanding waits.
    // The process pseudo-handle is borrowed, never passed to a closer.
    unsafe {
        let process = observe!(
            c,
            "Win32::System::Threading::GetCurrentProcess",
            GetCurrentProcess()
        );
        assert!(!process.0.is_null());
        for manual in [true, false] {
            for initial in [true, false] {
                let h = observe!(
                    c,
                    "Win32::System::Threading::CreateEventW",
                    CreateEventW(None, manual, initial, None)
                )?;
                assert!(!h.is_invalid());
                let mut flags = u32::MAX;
                observe!(
                    c,
                    "Win32::Foundation::GetHandleInformation",
                    GetHandleInformation(h, &mut flags)
                )?;
                assert_eq!(flags, 0);
                let mut dup = HANDLE::default();
                observe!(
                    c,
                    "Win32::Foundation::DuplicateHandle",
                    DuplicateHandle(
                        process,
                        h,
                        process,
                        &mut dup,
                        0,
                        false,
                        DUPLICATE_SAME_ACCESS
                    )
                )?;
                assert!(!dup.is_invalid() && dup != h);
                let mut needed = 0;
                let status = observe!(
                    c,
                    "Wdk::Foundation::NtQueryObject",
                    NtQueryObject(
                        Some(dup),
                        OBJECT_INFORMATION_CLASS(0),
                        None,
                        0,
                        Some(&mut needed)
                    )
                );
                // The zero-length rejection need not write ReturnLength.
                assert!(status.0 < 0, "NtQueryObject accepted zero bytes");
                let mut info = PUBLIC_OBJECT_BASIC_INFORMATION::default();
                let size = size_of_val(&info) as u32;
                assert!(needed == 0 || needed == size, "unexpected size {needed}");
                let mut written = 0;
                let status = observe!(
                    c,
                    "Wdk::Foundation::NtQueryObject",
                    NtQueryObject(
                        Some(dup),
                        OBJECT_INFORMATION_CLASS(0),
                        Some((&raw mut info).cast()),
                        size,
                        Some(&mut written)
                    )
                );
                assert_eq!(status.0, 0);
                assert_eq!(written, size);
                assert_eq!(info.HandleCount, 2);
                assert_ne!(info.GrantedAccess, 0);
                release!(c, "Win32::Foundation::HANDLE::free", h);
                let mut signalled = initial;
                for action in [0, 0, 1, 0, 0, 1, 1, 2, 0, 1, 0] {
                    match action {
                        1 => {
                            observe!(c, "Win32::System::Threading::SetEvent", SetEvent(dup))?;
                            signalled = true;
                        }
                        2 => {
                            observe!(c, "Win32::System::Threading::ResetEvent", ResetEvent(dup))?;
                            signalled = false;
                        }
                        _ => {
                            let wait = observe!(
                                c,
                                "Win32::System::Threading::WaitForSingleObject",
                                WaitForSingleObject(dup, 0)
                            );
                            assert_eq!(
                                wait,
                                if signalled {
                                    WAIT_OBJECT_0
                                } else {
                                    WAIT_TIMEOUT
                                }
                            );
                            signalled &= manual;
                        }
                    }
                }
                assert_eq!(observe!(c, "Wdk::Foundation::NtClose", NtClose(dup)).0, 0);
            }
        }
    }
    Ok(())
}

fn memory(c: &mut Counts) -> windows::core::Result<()> {
    // SAFETY: successful fixed, zero-initialized allocations are pointers to
    // at least the requested extent, with exclusive access until release.
    unsafe {
        assert!(
            observe!(c, "Win32::Foundation::LocalFree", LocalFree(None))
                .0
                .is_null()
        );
        for size in [1, 7, 8, 9, 15, 16, 17, 256, 4095, 4096, 4097, 65536] {
            for via_trait in [false, true] {
                let g = observe!(
                    c,
                    "Win32::System::Memory::GlobalAlloc",
                    GlobalAlloc(GMEM_FIXED | GMEM_ZEROINIT, size)
                )?;
                let l = observe!(
                    c,
                    "Win32::System::Memory::LocalAlloc",
                    LocalAlloc(LMEM_FIXED | LMEM_ZEROINIT, size)
                )?;
                assert!(!g.is_invalid() && !l.is_invalid() && g.0 != l.0);
                assert_eq!(g.0.addr() % 8, 0);
                assert!(GlobalSize(g) >= size && LocalSize(l) >= size);
                for ptr in [g.0, l.0] {
                    assert!(ptr.addr().checked_add(size - 1).is_some());
                    let bytes = std::slice::from_raw_parts_mut(ptr.cast::<u8>(), size);
                    assert!(bytes.iter().all(|&b| b == 0));
                    bytes.fill(0x5a);
                }
                if via_trait {
                    release!(c, "Win32::Foundation::HGLOBAL::free", g);
                    release!(c, "Win32::Foundation::HLOCAL::free", l);
                } else {
                    // This binding maps native success (NULL) to Err.
                    assert!(
                        observe!(c, "Win32::Foundation::GlobalFree", GlobalFree(Some(g))).is_err()
                    );
                    assert!(
                        observe!(c, "Win32::Foundation::LocalFree", LocalFree(Some(l)))
                            .0
                            .is_null()
                    );
                }
            }
        }
    }
    Ok(())
}

fn gdi(c: &mut Counts) {
    // SAFETY: locally owned objects never selected into a device context.
    unsafe {
        for n in 1..=32 {
            let r = CreateRectRgn(-n, n, 2 * n, 3 * n);
            assert!(!r.is_invalid());
            let mut out = RECT::default();
            let kind = observe!(c, "Win32::Graphics::Gdi::GetRgnBox", GetRgnBox(r, &mut out));
            assert_eq!(kind, SIMPLEREGION);
            assert_eq!(
                (out.left, out.top, out.right, out.bottom),
                (-n, n, 2 * n, 3 * n)
            );
            release!(c, "Win32::Graphics::Gdi::HRGN::free", r);
            let color = COLORREF((n as u32) * 0x10101);
            release!(
                c,
                "Win32::Graphics::Gdi::HBRUSH::free",
                CreateSolidBrush(color)
            );
            release!(
                c,
                "Win32::Graphics::Gdi::HPEN::free",
                CreatePen(PS_SOLID, n, color)
            );
            release!(
                c,
                "Win32::Graphics::Gdi::HBITMAP::free",
                CreateBitmap(n, n, 1, 1, None)
            );
        }
    }
}

fn main() -> windows::core::Result<()> {
    let mut counts = Counts::new();
    values(&mut counts);
    events(&mut counts)?;
    memory(&mut counts)?;
    gdi(&mut counts);
    let observations: Vec<_> = counts
        .into_iter()
        .map(|(id, calls)| {
            serde_json::json!({
                "id": id, "kind": "scenario", "calls": calls
            })
        })
        .collect();
    println!(
        "{}",
        serde_json::json!({"schema": 1, "observations": observations})
    );
    Ok(())
}
