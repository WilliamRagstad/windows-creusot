win32_spec! {
    mod windows.Win32.UI.WindowsAndMessaging {
        // BOOL::ok maps false to Err. Constrain the stable printable ASCII subset.
        #[ensures(32 <= ch@ && ch@ <= 126 ==>
            (match result { Ok(_) => true, Err(_) => false }) ==
                ((65 <= ch@ && ch@ <= 90) || (97 <= ch@ && ch@ <= 122)))]
        unsafe fn IsCharAlphaA(ch: i8) -> windows::core::Result<()>;

        #[ensures(32 <= ch@ && ch@ <= 126 ==>
            (match result { Ok(_) => true, Err(_) => false }) ==
                ((48 <= ch@ && ch@ <= 57) || (65 <= ch@ && ch@ <= 90) || (97 <= ch@ && ch@ <= 122)))]
        unsafe fn IsCharAlphaNumericA(ch: i8) -> windows::core::Result<()>;

        #[ensures(32 <= ch@ && ch@ <= 126 ==>
            (match result { Ok(_) => true, Err(_) => false }) ==
                (65 <= ch@ && ch@ <= 90))]
        unsafe fn IsCharUpperA(ch: i8) -> windows::core::Result<()>;

        #[ensures(32 <= ch@ && ch@ <= 126 ==>
            (match result { Ok(_) => true, Err(_) => false }) ==
                (97 <= ch@ && ch@ <= 122))]
        unsafe fn IsCharLowerA(ch: i8) -> windows::core::Result<()>;

        #[ensures(32 <= ch@ && ch@ <= 126 ==>
            (match result { Ok(_) => true, Err(_) => false }) ==
                ((65 <= ch@ && ch@ <= 90) || (97 <= ch@ && ch@ <= 122)))]
        unsafe fn IsCharAlphaW(ch: u16) -> windows::core::Result<()>;

        #[ensures(32 <= ch@ && ch@ <= 126 ==>
            (match result { Ok(_) => true, Err(_) => false }) ==
                ((48 <= ch@ && ch@ <= 57) || (65 <= ch@ && ch@ <= 90) || (97 <= ch@ && ch@ <= 122)))]
        unsafe fn IsCharAlphaNumericW(ch: u16) -> windows::core::Result<()>;

        #[ensures(32 <= ch@ && ch@ <= 126 ==>
            (match result { Ok(_) => true, Err(_) => false }) ==
                (65 <= ch@ && ch@ <= 90))]
        unsafe fn IsCharUpperW(ch: u16) -> windows::core::Result<()>;
    }
}
