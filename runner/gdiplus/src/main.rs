//! Single-use worker for the generated GDI+ probes. Never linked by consumers.
#![allow(non_snake_case)]
use std::os::windows::ffi::OsStrExt;
use std::ptr::{null, null_mut};
use windows::Win32::Graphics::Gdi as gdi;
use windows::Win32::Graphics::GdiPlus as gp;
use windows::Win32::System::Com as com;
use windows::Win32::UI::WindowsAndMessaging as ui;
use windows::core::{BOOL, GUID, PCWSTR};

struct Runner;
include!(env!("GDIP_CHECKS"));

const ARGB: i32 = 0x26200a;
const BLACK: u32 = 0xff000000;
const WHITE: u32 = 0xffffffff;

fn main() {
    // All pointers passed to the native layer are scoped to this process.
    // Abort the worker on failed setup, without using potentially invalid outputs.
    let mut run = Runner;
    unsafe {
        com::CoInitializeEx(None, com::COINIT_MULTITHREADED)
            .ok()
            .unwrap();
        let input = gp::GdiplusStartupInput {
            GdiplusVersion: 1,
            SuppressExternalCodecs: BOOL(1),
            ..Default::default()
        };
        let mut token = 0;
        assert_eq!(run.GdiplusStartup(&mut token, &input, null_mut()).0, 0);
        for seed in [1u32, 7, 23, 31] {
            exercise(&mut run, seed);
        }
        gp::GdiplusShutdown(token);
        com::CoUninitialize();
    }
}
