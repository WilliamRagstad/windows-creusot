//! A single-thread, isolated Windows GDI scenario runner.
mod checks;
use checks::{complexity, count, cycle, member, transfer};
use std::ptr::null_mut;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

// Emit a trace entry only after a real call returns. The parent accepts
// the trace only after the entire worker, including cleanup, succeeds.
macro_rules! event {
    ($name:ident($($arg:expr),* $(,)?)) => {{
        let result = $name($($arg),*);
        println!("{}", stringify!($name));
        result
    }};
}

unsafe fn modes(dc: HDC) {
    unsafe {
        cycle(
            AD_COUNTERCLOCKWISE.0..=AD_CLOCKWISE.0,
            || event!(GetArcDirection(dc)),
            |v| event!(SetArcDirection(dc, ARC_DIRECTION(v))),
        );
        cycle(
            TRANSPARENT.0 as i32..=OPAQUE.0 as i32,
            || event!(GetBkMode(dc)),
            |v| event!(SetBkMode(dc, BACKGROUND_MODE(v as u32))),
        );
        cycle(
            GM_COMPATIBLE.0..=GM_ADVANCED.0,
            || event!(GetGraphicsMode(dc)),
            |v| event!(SetGraphicsMode(dc, GRAPHICS_MODE(v))),
        );
        cycle(
            ALTERNATE.0..=WINDING.0,
            || event!(GetPolyFillMode(dc)),
            |v| event!(SetPolyFillMode(dc, CREATE_POLYGON_RGN_MODE(v))),
        );
        cycle(
            MM_TEXT.0..=MM_ANISOTROPIC.0,
            || event!(GetMapMode(dc)).0,
            |v| event!(SetMapMode(dc, HDC_MAP_MODE(v))),
        );
        cycle(
            R2_BLACK.0..=R2_WHITE.0,
            || event!(GetROP2(dc)).0,
            |v| event!(SetROP2(dc, R2_MODE(v))),
        );
        cycle(
            BLACKONWHITE.0..=HALFTONE.0,
            || event!(GetStretchBltMode(dc)),
            |v| {
                let old = event!(SetStretchBltMode(dc, STRETCH_BLT_MODE(v)));
                if v == HALFTONE.0 {
                    assert!(SetBrushOrgEx(dc, 0, 0, None).as_bool());
                }
                old
            },
        );
    }
}

// Both SDK records end in variable-length arrays. Use the actual extent
// of the declared palette and check the prefix layout at compile time.
#[repr(C)]
struct Indexed {
    header: BITMAPINFOHEADER,
    colors: [RGBQUAD; 256],
}

#[repr(C)]
struct Palette {
    version: u16,
    entries: u16,
    colors: [PALETTEENTRY; 16],
}

const _: () = {
    assert!(std::mem::offset_of!(Palette, colors) == std::mem::offset_of!(LOGPALETTE, palPalEntry));
    assert!(std::mem::offset_of!(Indexed, colors) == std::mem::offset_of!(BITMAPINFO, bmiColors));
    assert!(align_of::<Palette>() == align_of::<LOGPALETTE>());
    assert!(align_of::<Indexed>() == align_of::<BITMAPINFO>());
};

unsafe fn indexed_bitmap(dc: HDC, height: i32) -> HBITMAP {
    let info = Indexed {
        header: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: 32,
            biHeight: height,
            biPlanes: 1,
            biBitCount: 8,
            biClrUsed: 256,
            ..Default::default()
        },
        colors: [RGBQUAD::default(); 256],
    };
    let mut bits = null_mut();
    let bitmap = unsafe {
        event!(CreateDIBSection(
            Some(dc),
            (&raw const info).cast(),
            DIB_RGB_COLORS,
            &mut bits,
            None,
            0
        ))
    }
    .expect("indexed memory bitmap");
    assert!(!bitmap.0.is_null() && bitmap.0.addr() != usize::MAX);
    assert!(!bits.is_null());
    bitmap
}

unsafe fn colors(dc: HDC) {
    unsafe {
        let desc = Palette {
            version: 0x300,
            entries: 16,
            colors: [PALETTEENTRY::default(); 16],
        };
        let palette = CreatePalette((&raw const desc).cast());
        assert!(!palette.is_invalid());
        let values = [11u8, 41, 79, 151].map(|r| PALETTEENTRY {
            peRed: r,
            peGreen: 255 - r,
            peBlue: r / 2,
            peFlags: 0,
        });
        let colors = values.map(|e| RGBQUAD {
            rgbBlue: e.peBlue,
            rgbGreen: e.peGreen,
            rgbRed: e.peRed,
            rgbReserved: 0,
        });
        for (start, len) in [(0, 4), (7, 2), (15, 1)] {
            transfer(start, len);
            let mut out = [PALETTEENTRY::default(); 4];
            count(
                event!(SetPaletteEntries(palette, start, &values[..len])),
                len,
                16 - start as usize,
            );
            count(
                event!(GetPaletteEntries(palette, start, Some(&mut out[..len]))),
                len,
                16 - start as usize,
            );
            assert_eq!(out[..len], values[..len]);
        }
        // A short read at the end must preserve the untouched suffix.
        let mut tail = [values[3]; 3];
        transfer(15, tail.len());
        count(
            event!(GetPaletteEntries(palette, 15, Some(&mut tail))),
            3,
            1,
        );
        assert_eq!(tail, [values[0], values[3], values[3]]);
        assert!(DeleteObject(palette.into()).as_bool());

        for (start, len) in [(0, 4), (125, 3), (255, 1)] {
            transfer(start, len);
            let mut out = [RGBQUAD::default(); 4];
            count(
                event!(SetDIBColorTable(dc, start, &colors[..len])),
                len,
                256 - start as usize,
            );
            count(
                event!(GetDIBColorTable(dc, start, &mut out[..len])),
                len,
                256 - start as usize,
            );
            assert_eq!(out[..len], colors[..len]);
        }
    }
}

unsafe fn rectangle(x: i32, y: i32, r: i32, b: i32) -> HRGN {
    let result = unsafe { CreateRectRgn(x, y, r, b) };
    assert!(!result.is_invalid());
    result
}

unsafe fn regions(dc: HDC) {
    unsafe {
        let a = rectangle(2, 3, 14, 15);
        let b = rectangle(8, 9, 20, 21);
        let out = rectangle(0, 0, 0, 0);
        let copy = rectangle(0, 0, 0, 0);
        assert_eq!(event!(GetClipRgn(dc, copy)), 0);
        let system = event!(GetRandomRgn(dc, copy, SYSRGN as i32));
        assert!((-1..=1).contains(&system));

        for op in [RGN_AND, RGN_OR, RGN_XOR, RGN_DIFF, RGN_COPY] {
            let second = (op != RGN_COPY).then_some(b);
            let actual = event!(CombineRgn(Some(out), Some(a), second, op));
            let expected = if op == RGN_AND || op == RGN_COPY {
                SIMPLEREGION
            } else {
                COMPLEXREGION
            };
            assert_eq!(complexity(actual.0), expected.0);
            for y in 0..24 {
                for x in 0..24 {
                    let first = (2..14).contains(&x) && (3..15).contains(&y);
                    let other = (8..20).contains(&x) && (9..21).contains(&y);
                    assert_eq!(PtInRegion(out, x, y).as_bool(), member(op.0, first, other));
                }
            }

            // The same operation performed by the DC should select the
            // identical region. RGN_COPY uses its explicit argument.
            assert_eq!(event!(SelectClipRgn(dc, Some(a))), SIMPLEREGION);
            let operand = if op == RGN_COPY { a } else { b };
            let selected = event!(ExtSelectClipRgn(dc, Some(operand), op));
            assert_ne!(complexity(selected.0), RGN_ERROR.0);
            assert_eq!(event!(GetClipRgn(dc, copy)), 1);
            assert!(EqualRgn(copy, out).as_bool());
        }
        // The last operation copied A. Offset the application clip and
        // its independently owned twin and verify both positions.
        assert_eq!(event!(OffsetRgn(out, 1, 2)), SIMPLEREGION);
        assert_eq!(event!(OffsetClipRgn(dc, 1, 2)), SIMPLEREGION);
        assert_eq!(event!(GetClipRgn(dc, copy)), 1);
        assert!(EqualRgn(copy, out).as_bool());
        let mut bounds = RECT::default();
        assert_eq!(event!(GetClipBox(dc, &mut bounds)), SIMPLEREGION);
        assert_eq!(
            bounds,
            RECT {
                left: 3,
                top: 5,
                right: 15,
                bottom: 17
            }
        );
        // A clip update can report COMPLEXREGION even when the visible
        // pixels form a rectangle. Verify the geometry independently on
        // every pixel of the 32x32 memory bitmap, including the edges.
        let intersected = event!(IntersectClipRect(dc, 4, 6, 12, 14));
        assert!(matches!(intersected, SIMPLEREGION | COMPLEXREGION));
        for y in 0..32 {
            for x in 0..32 {
                assert_eq!(
                    PtVisible(dc, x, y).as_bool(),
                    (4..12).contains(&x) && (6..14).contains(&y)
                );
            }
        }
        assert_eq!(event!(ExcludeClipRect(dc, 6, 8, 10, 12)), COMPLEXREGION);
        for y in 0..32 {
            for x in 0..32 {
                assert_eq!(
                    PtVisible(dc, x, y).as_bool(),
                    (4..12).contains(&x)
                        && (6..14).contains(&y)
                        && !((6..10).contains(&x) && (8..12).contains(&y))
                );
            }
        }
        let empty = event!(IntersectClipRect(dc, 18, 19, 20, 21));
        assert_ne!(complexity(empty.0), RGN_ERROR.0);
        assert_eq!(GetClipBox(dc, &mut bounds), NULLREGION);
        assert_ne!(
            complexity(event!(ExtSelectClipRgn(dc, None, RGN_COPY)).0),
            RGN_ERROR.0
        );
        assert_eq!(event!(GetClipRgn(dc, copy)), 0);
        assert_eq!(event!(SelectClipRgn(dc, Some(a))), SIMPLEREGION);
        assert_eq!(event!(SetMetaRgn(dc)), SIMPLEREGION);
        assert_eq!(event!(GetClipRgn(dc, copy)), 0);
        assert!(PtVisible(dc, 4, 5).as_bool() && !PtVisible(dc, 22, 23).as_bool());
        assert_eq!(
            event!(CombineRgn(Some(a), Some(a), Some(a), RGN_DIFF)),
            NULLREGION
        );
        for region in [out, copy, b, a] {
            assert!(DeleteObject(region.into()).as_bool());
        }
    }
}

unsafe fn hidden_window() {
    unsafe {
        // Use the system's STATIC class on this thread. WS_VISIBLE is
        // absent, no other process's HWND or desktop DC is consulted.
        let window = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("STATIC"),
            w!("GDI test"),
            WS_POPUP,
            0,
            0,
            64,
            64,
            None,
            None,
            None,
            None,
        )
        .expect("private hidden window");
        assert!(!IsWindowVisible(window).as_bool());
        let copy = rectangle(0, 0, 0, 0);
        let mut bounds = RECT::default();
        assert_eq!(event!(GetWindowRgn(window, copy)), RGN_ERROR);
        assert_eq!(event!(GetWindowRgnBox(window, &mut bounds)), RGN_ERROR);

        let owned = rectangle(0, 0, 32, 32);
        // The system owns this HRGN after the successful transfer.
        assert_ne!(SetWindowRgn(window, Some(owned), false), 0);
        assert_eq!(event!(GetWindowRgn(window, copy)), SIMPLEREGION);
        assert_eq!(event!(GetWindowRgnBox(window, &mut bounds)), SIMPLEREGION);
        assert_eq!(
            bounds,
            RECT {
                left: 0,
                top: 0,
                right: 32,
                bottom: 32
            }
        );
        assert!(PtInRegion(copy, 31, 31).as_bool());
        assert!(!PtInRegion(copy, 32, 32).as_bool());

        assert!(ValidateRect(Some(window), None).as_bool());
        assert_eq!(event!(GetUpdateRgn(window, copy, false)), NULLREGION);
        let dirty = RECT {
            left: 1,
            top: 1,
            right: 8,
            bottom: 8,
        };
        assert!(InvalidateRect(Some(window), Some(&dirty), false).as_bool());
        // A hidden window can have an empty update area.
        let update = event!(GetUpdateRgn(window, copy, false));
        assert_ne!(complexity(update.0), RGN_ERROR.0);
        let dc = GetDC(Some(window));
        assert!(!dc.is_invalid());
        let excluded = event!(ExcludeUpdateRgn(dc, window));
        assert_ne!(complexity(excluded), RGN_ERROR.0);
        assert_eq!(ReleaseDC(Some(window), dc), 1);
        assert!(ValidateRect(Some(window), None).as_bool());
        assert_eq!(event!(GetUpdateRgn(window, copy, false)), NULLREGION);
        assert!(DeleteObject(copy.into()).as_bool());
        DestroyWindow(window).unwrap();
    }
}

fn main() {
    // SAFETY: all handles are created and released on this thread, and
    // selected bitmaps are restored before deletion. Failed setup aborts
    // the worker and prevents publication of a partial scenario.
    unsafe {
        for height in [-32, 32] {
            let dc = CreateCompatibleDC(None);
            assert!(!dc.is_invalid());
            let bitmap = indexed_bitmap(dc, height);
            let original = SelectObject(dc, bitmap.into());
            assert!(!original.is_invalid());
            modes(dc);
            colors(dc);
            regions(dc);
            assert_eq!(SelectObject(dc, original), bitmap.into());
            assert!(DeleteObject(bitmap.into()).as_bool());
            assert!(DeleteDC(dc).as_bool());
        }
        hidden_window();
    }
}
