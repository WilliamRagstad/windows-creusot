win32_spec! {
    mod windows.Win32.UI.Controls {
        // BOOL::ok maps false to Err. Constrain the stable printable ASCII subset.
        #[ensures(32 <= ch@ && ch@ <= 126 ==>
            (match result { Ok(_) => true, Err(_) => false }) ==
                (97 <= ch@ && ch@ <= 122))]
        unsafe fn IsCharLowerW(ch: u16) -> windows::core::Result<()>;
    }
}
