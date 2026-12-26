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
                // The duplicate keeps the object alive. Its count must fall
                // even though the released Rust wrapper kept its old bits.
                info.HandleCount = 0;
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
                assert_eq!(info.HandleCount, 1);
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
        let mut global_resized = 0;
        let mut local_resized = 0;
        for size in [1, 7, 8, 9, 15, 16, 17, 256, 4095, 4096, 4097, 65536] {
            for via_trait in [false, true] {
                let mut g = observe!(
                    c,
                    "Win32::System::Memory::GlobalAlloc",
                    GlobalAlloc(GMEM_FIXED | GMEM_ZEROINIT, size)
                )?;
                let mut l = observe!(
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
                assert_eq!(
                    observe!(c, "Win32::System::Memory::GlobalHandle", GlobalHandle(g.0))?,
                    g
                );
                assert_eq!(
                    observe!(c, "Win32::System::Memory::LocalHandle", LocalHandle(l.0))?,
                    l
                );
                // Without MOVEABLE a resize must take place in situ. The
                // allocator may refuse even a shrink. On failure the original
                // block remains valid, including the full initialized suffix.
                let smaller = (size / 2).max(1);
                let global = observe!(
                    c,
                    "Win32::System::Memory::GlobalReAlloc",
                    GlobalReAlloc(g, smaller, 0)
                );
                let local = observe!(
                    c,
                    "Win32::System::Memory::LocalReAlloc",
                    LocalReAlloc(Some(l), smaller, 0)
                );
                for (ptr, result, successes) in [
                    (&mut g.0, global.map(|h| h.0), &mut global_resized),
                    (&mut l.0, local.map(|h| h.0), &mut local_resized),
                ] {
                    let retained = match result {
                        Ok(next) => {
                            assert_eq!(*ptr, next);
                            *ptr = next;
                            *successes += usize::from(smaller < size);
                            smaller
                        }
                        Err(e) => {
                            assert_eq!(e.code().0 as u32, 0x80070008, "resize of {size}");
                            size
                        }
                    };
                    assert!(
                        std::slice::from_raw_parts(ptr.cast::<u8>(), retained)
                            .iter()
                            .all(|b| *b == 0x5a)
                    );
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
        assert!(global_resized > 0 && local_resized > 0);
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

fn heap(c: &mut Counts) -> windows::core::Result<()> {
    // SAFETY: all addresses below belong to these successful allocations.
    // After a resize only the returned pointer is accessible.
    unsafe {
        let process = observe!(c, "Win32::System::Memory::GetProcessHeap", GetProcessHeap())?;
        let private = observe!(
            c,
            "Win32::System::Memory::HeapCreate",
            HeapCreate(HEAP_FLAGS(0), 0, 0)
        )?;
        assert!(!private.is_invalid() && !process.is_invalid() && private != process);
        for heap in [private, process] {
            for length in [1, 15, 16, 17, 127, 512, 4095, 4096, 4097] {
                let ptr = observe!(
                    c,
                    "Win32::System::Memory::HeapAlloc",
                    HeapAlloc(heap, HEAP_ZERO_MEMORY, length)
                );
                assert!(
                    !ptr.is_null()
                        && ptr.addr() % 16 == 0
                        && ptr.addr().checked_add(length - 1).is_some()
                );
                let bytes = std::slice::from_raw_parts_mut(ptr.cast::<u8>(), length);
                assert!(bytes.iter().all(|b| *b == 0));
                bytes.fill(7);
                let new_len = length + 64;
                let ptr = observe!(
                    c,
                    "Win32::System::Memory::HeapReAlloc",
                    HeapReAlloc(heap, HEAP_ZERO_MEMORY, Some(ptr), new_len)
                );
                assert!(
                    !ptr.is_null()
                        && ptr.addr() % 16 == 0
                        && ptr.addr().checked_add(new_len - 1).is_some()
                );
                let bytes = std::slice::from_raw_parts(ptr.cast::<u8>(), new_len);
                assert!(bytes[..length].iter().all(|b| *b == 7));
                assert!(bytes[length..].iter().all(|b| *b == 0));
                let sevens = vec![7u8; new_len];
                assert_eq!(
                    observe!(
                        c,
                        "Win32::System::Memory::RtlCompareMemory",
                        RtlCompareMemory(ptr, sevens.as_ptr().cast(), new_len)
                    ),
                    length
                );
                assert_eq!(
                    observe!(
                        c,
                        "Win32::System::Memory::RtlCompareMemory",
                        RtlCompareMemory(ptr, ptr, new_len)
                    ),
                    new_len
                );
                let mut local = MEMORY_BASIC_INFORMATION::default();
                let mut remote = MEMORY_BASIC_INFORMATION::default();
                let size = size_of_val(&local);
                assert_eq!(
                    observe!(
                        c,
                        "Win32::System::Memory::VirtualQuery",
                        VirtualQuery(Some(ptr), &mut local, size)
                    ),
                    size
                );
                assert_eq!(
                    observe!(
                        c,
                        "Win32::System::Memory::VirtualQueryEx",
                        VirtualQueryEx(GetCurrentProcess(), Some(ptr), &mut remote, size)
                    ),
                    size
                );
                assert_eq!(local.BaseAddress, remote.BaseAddress);
                assert_eq!(local.State, MEM_COMMIT);
                assert!(
                    ptr.addr() >= local.BaseAddress.addr()
                        && ptr.addr() - local.BaseAddress.addr() < local.RegionSize
                );
                HeapFree(heap, HEAP_FLAGS(0), Some(ptr))?;
            }
        }
        HeapDestroy(private)?;
    }
    Ok(())
}

fn automation(c: &mut Counts) -> windows::core::Result<()> {
    use windows::Win32::System::Ole::*;
    use windows::core::PSTR;
    // The pinned projection uses PSTR for a single signed byte output.
    // Guard both adjacent bytes and never interpret this storage as a string.
    unsafe {
        for x in [VARIANT_FALSE, VARIANT_TRUE] {
            let mut slot = [0x55, 0xaa, 0x55];
            observe!(
                c,
                "Win32::System::Ole::VarI1FromBool",
                VarI1FromBool(x, PSTR(&mut slot[1]))
            )?;
            assert_eq!(slot, [0x55, x.0 as u8, 0x55]);
            assert_eq!(
                observe!(c, "Win32::System::Ole::VarI2FromBool", VarI2FromBool(x))?,
                x.0
            );
            assert_eq!(
                observe!(c, "Win32::System::Ole::VarI4FromBool", VarI4FromBool(x))?,
                i32::from(x.0)
            );
            assert_eq!(
                observe!(c, "Win32::System::Ole::VarI8FromBool", VarI8FromBool(x))?,
                i64::from(x.0)
            );
            assert_eq!(
                observe!(c, "Win32::System::Ole::VarUI1FromBool", VarUI1FromBool(x))?,
                x.0 as u8
            );
            assert_eq!(
                observe!(c, "Win32::System::Ole::VarUI2FromBool", VarUI2FromBool(x))?,
                x.0 as u16
            );
            assert_eq!(
                observe!(c, "Win32::System::Ole::VarUI4FromBool", VarUI4FromBool(x))?,
                x.0 as u32
            );
            assert_eq!(
                observe!(c, "Win32::System::Ole::VarUI8FromBool", VarUI8FromBool(x))?,
                x.0 as u64
            );
        }
        for word in (0..=u16::MAX as u64).chain([
            i32::MIN as u64,
            i32::MAX as u64,
            u32::MAX as u64,
            i64::MIN as u64,
            i64::MAX as u64,
            u64::MAX,
        ]) {
            macro_rules! narrow {
                ($id:literal,$api:ident,$ty:ty) => {{
                    let x = word as $ty;
                    let mut slot = [0xab, (word as u8) ^ 0xff, 0xcd];
                    let result = observe!(c, $id, $api(x, PSTR(&mut slot[1])));
                    let expected = i8::try_from(x).ok();
                    assert_eq!(
                        result.ok().map(|()| slot[1] as i8),
                        expected,
                        "{}({x})",
                        $id
                    );
                    assert_eq!((slot[0], slot[2]), (0xab, 0xcd));
                }};
            }
            narrow!("Win32::System::Ole::VarI1FromI2", VarI1FromI2, i16);
            narrow!("Win32::System::Ole::VarI1FromI4", VarI1FromI4, i32);
            narrow!("Win32::System::Ole::VarI1FromI8", VarI1FromI8, i64);
            narrow!("Win32::System::Ole::VarI1FromUI1", VarI1FromUI1, u8);
            narrow!("Win32::System::Ole::VarI1FromUI2", VarI1FromUI2, u16);
            narrow!("Win32::System::Ole::VarI1FromUI4", VarI1FromUI4, u32);
            narrow!("Win32::System::Ole::VarI1FromUI8", VarI1FromUI8, u64);
        }
    }
    Ok(())
}

fn main() -> windows::core::Result<()> {
    let mut counts = Counts::new();
    values(&mut counts);
    events(&mut counts).expect("event ownership");
    memory(&mut counts).expect("fixed memory");
    gdi(&mut counts);
    heap(&mut counts).expect("private heap");
    automation(&mut counts).expect("Automation conversions");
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
