win32_spec! {
    mod windows.Win32.Storage.FileSystem {
        /// Only a strictly positive count below capacity locates a terminator.
        /// Required-size replies may exceed capacity and include the terminator.
        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(0 < result@ && result@ < (^out)@.len() ==> (^out)@[result@]@ == 0)]
        unsafe fn GetFinalPathNameByHandleW(
            file: HANDLE,
            out: &mut [u16],
            flags: GETFINALPATHNAMEBYHANDLE_FLAGS,
        ) -> u32;

        /// The ANSI length convention here requires Windows 7 or later.
        #[requires(0 < (*out)@.len() && (*out)@.len() <= 4294967295)]
        #[ensures((^out)@.len() == (*out)@.len())]
        #[ensures(0 < result@ && result@ < (^out)@.len() ==> (^out)@[result@]@ == 0)]
        unsafe fn GetFinalPathNameByHandleA(
            file: HANDLE,
            out: &mut [u8],
            flags: GETFINALPATHNAMEBYHANDLE_FLAGS,
        ) -> u32;

        /// The drive list ends with one extra NUL after the last drive string.
        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && result@ < (^b)@.len() ==>
                    (^b)@[result@ - 1]@ == 0 && (^b)@[result@]@ == 0),
        })]
        unsafe fn GetLogicalDriveStringsW(out: Option<&mut [u16]>) -> u32;

        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && result@ < (^b)@.len() ==>
                    (^b)@[result@ - 1]@ == 0 && (^b)@[result@]@ == 0),
        })]
        unsafe fn GetLogicalDriveStringsA(out: Option<&mut [u8]>) -> u32;

        /// A successful path query says nothing about existence or access.
        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && result@ < (^b)@.len() ==> (^b)@[result@]@ == 0),
        })]
        unsafe fn GetTempPathA(out: Option<&mut [u8]>) -> u32;

        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && result@ < (^b)@.len() ==> (^b)@[result@]@ == 0),
        })]
        unsafe fn GetTempPath2W(out: Option<&mut [u16]>) -> u32;

        #[requires(match out { None => true, Some(b) => (*b)@.len() <= 4294967295 })]
        #[ensures(match out {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                (0 < result@ && result@ < (^b)@.len() ==> (^b)@[result@]@ == 0),
        })]
        unsafe fn GetTempPath2A(out: Option<&mut [u8]>) -> u32;
    }
}
