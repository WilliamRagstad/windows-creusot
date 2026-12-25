win32_spec! {
    mod windows.Win32.Graphics.Gdi {
        // The binding converts a Rust slice length to a DWORD. Keep empty
        // buffers and null queries out of this bounded transfer contract.
        #[requires(0 < colors@.len() && start@ + colors@.len() <= 4294967295)]
        #[ensures(result@ <= colors@.len())]
        unsafe fn GetDIBColorTable(dc: HDC, start: u32, colors: &mut [RGBQUAD]) -> u32;

        #[requires(0 < colors@.len() && start@ + colors@.len() <= 4294967295)]
        #[ensures(result@ <= colors@.len())]
        unsafe fn SetDIBColorTable(dc: HDC, start: u32, colors: &[RGBQUAD]) -> u32;

        #[requires(match entries {
            Some(e) => 0 < (*e)@.len() && start@ + (*e)@.len() <= 4294967295,
            None => false,
        })]
        #[ensures(match entries { Some(e) => result@ <= (*e)@.len(), None => false })]
        unsafe fn GetPaletteEntries(palette: HPALETTE, start: u32,
            entries: Option<&mut [PALETTEENTRY]>) -> u32;

        #[requires(0 < entries@.len() && start@ + entries@.len() <= 4294967295)]
        #[ensures(result@ <= entries@.len())]
        unsafe fn SetPaletteEntries(palette: HPALETTE, start: u32, entries: &[PALETTEENTRY]) -> u32;
    }
}
