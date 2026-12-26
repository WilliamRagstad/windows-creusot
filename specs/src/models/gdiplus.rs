//! Numeric bounds and client-side observations for the native flat API.
//! These predicates never grant read or write access through a raw pointer.
use creusot_std::{prelude::*, std::ptr::PointerExt};
use windows::Win32::Graphics::GdiPlus as gp;

/// The complete contiguous Status enum in gdiplustypes.h, including 1.1.
#[logic(open)]
pub fn status(value: gp::Status) -> bool {
    pearlite! { 0 <= value.0@ && value.0@ <= 21 }
}

/// Signed i32 projection of StringFormatFlags. BypassGDI occupies bit 31.
/// The remaining valid bits are 0..2, 5 and 10..14.
#[logic(open)]
pub fn string_format(flags: i32) -> bool {
    pearlite! {
        let low = if flags@ < 0 { flags@ + 2147483648 } else { flags@ };
        low < 32768 && (low / 8) % 4 == 0 && (low / 64) % 16 == 0
    }
}

/// The last addressed byte must fit. An empty array imposes no address bound.
#[logic(open)]
pub fn buffer(address: usize, bytes: Int) -> bool {
    pearlite! {
        bytes == 0 || (0 < bytes && address@ != 0 && address@ + bytes - 1 <= usize::MAX@)
    }
}

/// Each codec descriptor has two GUIDs, four UINTs and seven pointers.
/// Codec names and signatures may require additional bytes after the table.
#[logic(open)]
pub fn codec_table(count: u32, bytes: u32) -> bool {
    pearlite! { count@ * (48 + 7 * (usize::BITS@ / 8)) <= bytes@ }
}

/// The fifteen concrete PixelFormat definitions in gdipluspixelformats.h,
/// in index order. Zero (DontCare) is handled at individual call sites.
#[logic(open)]
pub fn pixel_format(format: i32) -> bool {
    pearlite! {
        format@ == 0x00030101 || format@ == 0x00030402 || format@ == 0x00030803 ||
        format@ == 0x00101004 || format@ == 0x00021005 || format@ == 0x00021006 ||
        format@ == 0x00061007 || format@ == 0x00021808 || format@ == 0x00022009 ||
        format@ == 0x0026200a || format@ == 0x000e200b || format@ == 0x0010300c ||
        format@ == 0x0034400d || format@ == 0x001c400e || format@ == 0x0000200f
    }
}

/// An array may begin at either end of the allocation. Pixel format bits
/// 8..15 encode the number of bits in a pixel, including packed 1/4 bpp.
#[logic(open)]
pub fn scanlines(
    scan0: Option<*const u8>,
    width: i32,
    height: i32,
    stride: i32,
    format: i32,
) -> bool {
    pearlite! {
        width@ > 0 && height@ > 0 &&
        match scan0 {
            None => true,
            Some(p) => p.is_null_logic() || (
                stride@ % 4 == 0 && format@ > 0 &&
                (format@ / 256) % 256 > 0 &&
                (forall<row: Int> 0 <= row && row < height@ ==>
                    0 < p.addr_logic()@ + row * stride@ &&
                    p.addr_logic()@ + row * stride@ +
                        (width@ * ((format@ / 256) % 256) + 7) / 8 - 1 <= usize::MAX@)
            ),
        }
    }
}

/// ARGB/PARGB have four channels, RGB three, and other selectors one.
/// Every unused channel must be null, even when the caller has extra space.
#[logic(open)]
pub fn histogram(
    format: gp::HistogramFormat,
    entries: u32,
    ch0: *mut u32,
    ch1: *mut u32,
    ch2: *mut u32,
    ch3: *mut u32,
) -> bool {
    pearlite! {
        entries@ == 256 && buffer(ch0.addr_logic(), 1024) &&
        (if format.0@ <= 2 {
            buffer(ch1.addr_logic(), 1024) && buffer(ch2.addr_logic(), 1024)
        } else {
            ch1.is_null_logic() && ch2.is_null_logic()
        }) &&
        (if format.0@ <= 1 { buffer(ch3.addr_logic(), 1024) } else { ch3.is_null_logic() })
    }
}

/// Read or write (or both), with an independent UserInputBuf bit.
#[logic(open)]
pub fn lock_mode(flags: u32) -> bool {
    pearlite! { flags@ <= 7 && flags@ % 4 != 0 }
}

/// One observed successful LockBits. Keep the allocation generation distinct
/// from its address to prevent reuse across a dispose/recreate cycle.
pub struct PixelLock {
    pub generation: Int,
    pub bitmap: *mut gp::GpBitmap,
    pub descriptor: *mut gp::BitmapData,
    pub flags: u32,
    pub pixels: gp::BitmapData,
}

/// The caller must retain the descriptor until the matching unlock. The
/// region may be smaller than the underlying bitmap and use another format.
#[logic(open)]
pub fn locked(
    lock: PixelLock,
    generation: Int,
    bitmap: *mut gp::GpBitmap,
    descriptor: *mut gp::BitmapData,
    flags: u32,
    format: i32,
) -> bool {
    pearlite! {
        generation >= 0 && lock.generation == generation &&
        !bitmap.is_null_logic() && lock.bitmap == bitmap &&
        !descriptor.is_null_logic() && lock.descriptor == descriptor &&
        lock_mode(flags) && lock.flags == flags &&
        pixel_format(lock.pixels.PixelFormat) &&
        (format@ == 0 || lock.pixels.PixelFormat == format) &&
        !lock.pixels.Scan0.is_null_logic() &&
        lock.pixels.Width@ > 0 && lock.pixels.Height@ > 0
    }
}

/// Tie a descriptor snapshot to storage already owned by the caller.
/// The descriptor and the temporary pixel buffer need separate permissions.
#[logic(open)]
pub fn descriptor_view(
    lock: PixelLock,
    permission: &creusot_std::ghost::Perm<*const gp::BitmapData>,
) -> bool {
    pearlite! {
        lock.descriptor as *const gp::BitmapData == *permission.ward() &&
        lock.pixels == permission.val()
    }
}

/// Consume an observed lock on successful UnlockBits only. Recovery after a
/// failed native call requires a fresh observation of the bitmap.
#[logic(open)]
pub fn unlocked(
    before: PixelLock,
    generation: Int,
    bitmap: *mut gp::GpBitmap,
    descriptor: *mut gp::BitmapData,
    outcome: gp::Status,
    after: Option<PixelLock>,
) -> bool {
    pearlite! {
        locked(before, generation, bitmap, descriptor, before.flags, before.pixels.PixelFormat)
        && status(outcome) && (outcome.0@ == 0 ==> after == None)
    }
}

/// The two extended constructors in gdiplusinit.h use version 2 or 3.
/// Accept the transparency byte and the two public low-order options only.
#[logic(open)]
pub fn startup_extended(input: gp::GdiplusStartupInputEx) -> bool {
    pearlite! {
        let bits = if input.StartupParameters@ < 0 {
            input.StartupParameters@ + 4294967296
        } else {
            input.StartupParameters@
        };
        (input.Base.GdiplusVersion@ == 2 || input.Base.GdiplusVersion@ == 3)
            && bits % 16777216 < 4
    }
}

/// Explicit observations of a successful startup. Without suppression,
/// supplying an output object is optional and its callbacks are both null.
/// The hook identifier is independent of the GdiplusStartup token.
#[logic(open)]
pub fn startup_output(
    input: gp::GdiplusStartupInput,
    output: Option<gp::GdiplusStartupOutput>,
) -> bool {
    pearlite! {
        let suppress = input.SuppressBackgroundThread.0@ != 0;
        match output {
            None => !suppress,
            Some(out) => (out.NotificationHook@ != 0) == suppress
                && (out.NotificationUnhook@ != 0) == suppress,
        }
    }
}
