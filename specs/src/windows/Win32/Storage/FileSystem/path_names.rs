win32_spec! {
    mod windows.Win32.Storage.FileSystem {
        // Required-size replies may exceed capacity and include the terminator.
        // Omit the optional pointer into the borrowed output buffer.
        #[requires(part == None)]
        #[requires(match buffer { None => true, Some(b) => (*b)@.len() <= u32::MAX@ })]
        #[ensures(match buffer {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                ((^b)@.len() > 0 ==> result@ != (^b)@.len()) &&
                (0 < result@ && result@ < (^b)@.len() ==>
                    (^b)@[result@]@ == 0 &&
                    (forall<i: Int> 0 <= i && i < result@ ==> (^b)@[i]@ != 0)),
        })]
        unsafe fn GetFullPathNameA<P0: Param<PCSTR>>(
            file: P0,
            buffer: Option<&mut [u8]>,
            part: Option<*mut PSTR>,
        ) -> u32;

        #[requires(part == None)]
        #[requires(match buffer { None => true, Some(b) => (*b)@.len() <= u32::MAX@ })]
        #[ensures(match buffer {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                ((^b)@.len() > 0 ==> result@ != (^b)@.len()) &&
                (0 < result@ && result@ < (^b)@.len() ==>
                    (^b)@[result@]@ == 0 &&
                    (forall<i: Int> 0 <= i && i < result@ ==> (^b)@[i]@ != 0)),
        })]
        unsafe fn GetFullPathNameW<P0: Param<PCWSTR>>(
            file: P0,
            buffer: Option<&mut [u16]>,
            part: Option<*mut PWSTR>,
        ) -> u32;

        #[requires(part == None)]
        #[requires(match buffer { None => true, Some(b) => (*b)@.len() <= u32::MAX@ })]
        #[ensures(match buffer {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                ((^b)@.len() > 0 ==> result@ != (^b)@.len()) &&
                (0 < result@ && result@ < (^b)@.len() ==>
                    (^b)@[result@]@ == 0 &&
                    (forall<i: Int> 0 <= i && i < result@ ==> (^b)@[i]@ != 0)),
        })]
        unsafe fn GetFullPathNameTransactedA<P0: Param<PCSTR>>(
            file: P0,
            buffer: Option<&mut [u8]>,
            part: Option<*mut PSTR>,
            transaction: HANDLE,
        ) -> u32;

        #[requires(part == None)]
        #[requires(match buffer { None => true, Some(b) => (*b)@.len() <= u32::MAX@ })]
        #[ensures(match buffer {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                ((^b)@.len() > 0 ==> result@ != (^b)@.len()) &&
                (0 < result@ && result@ < (^b)@.len() ==>
                    (^b)@[result@]@ == 0 &&
                    (forall<i: Int> 0 <= i && i < result@ ==> (^b)@[i]@ != 0)),
        })]
        unsafe fn GetFullPathNameTransactedW<P0: Param<PCWSTR>>(
            file: P0,
            buffer: Option<&mut [u16]>,
            part: Option<*mut PWSTR>,
            transaction: HANDLE,
        ) -> u32;

        #[requires(match short { None => true, Some(b) => (*b)@.len() <= u32::MAX@ })]
        #[ensures(match short {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                ((^b)@.len() > 0 ==> result@ != (^b)@.len()) &&
                (0 < result@ && result@ < (^b)@.len() ==>
                    (^b)@[result@]@ == 0 &&
                    (forall<i: Int> 0 <= i && i < result@ ==> (^b)@[i]@ != 0)),
        })]
        unsafe fn GetShortPathNameA<P0: Param<PCSTR>>(long: P0, short: Option<&mut [u8]>) -> u32;

        #[requires(match short { None => true, Some(b) => (*b)@.len() <= u32::MAX@ })]
        #[ensures(match short {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                ((^b)@.len() > 0 ==> result@ != (^b)@.len()) &&
                (0 < result@ && result@ < (^b)@.len() ==>
                    (^b)@[result@]@ == 0 &&
                    (forall<i: Int> 0 <= i && i < result@ ==> (^b)@[i]@ != 0)),
        })]
        unsafe fn GetShortPathNameW<P0: Param<PCWSTR>>(long: P0, short: Option<&mut [u16]>) -> u32;

        #[requires(match long { None => true, Some(b) => (*b)@.len() <= u32::MAX@ })]
        #[ensures(match long {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                ((^b)@.len() > 0 ==> result@ != (^b)@.len()) &&
                (0 < result@ && result@ < (^b)@.len() ==>
                    (^b)@[result@]@ == 0 &&
                    (forall<i: Int> 0 <= i && i < result@ ==> (^b)@[i]@ != 0)),
        })]
        unsafe fn GetLongPathNameA<P0: Param<PCSTR>>(short: P0, long: Option<&mut [u8]>) -> u32;

        #[requires(match long { None => true, Some(b) => (*b)@.len() <= u32::MAX@ })]
        #[ensures(match long {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                ((^b)@.len() > 0 ==> result@ != (^b)@.len()) &&
                (0 < result@ && result@ < (^b)@.len() ==>
                    (^b)@[result@]@ == 0 &&
                    (forall<i: Int> 0 <= i && i < result@ ==> (^b)@[i]@ != 0)),
        })]
        unsafe fn GetLongPathNameW<P0: Param<PCWSTR>>(short: P0, long: Option<&mut [u16]>) -> u32;

        #[requires(match long { None => true, Some(b) => (*b)@.len() <= u32::MAX@ })]
        #[ensures(match long {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                ((^b)@.len() > 0 ==> result@ != (^b)@.len()) &&
                (0 < result@ && result@ < (^b)@.len() ==>
                    (^b)@[result@]@ == 0 &&
                    (forall<i: Int> 0 <= i && i < result@ ==> (^b)@[i]@ != 0)),
        })]
        unsafe fn GetLongPathNameTransactedA<P0: Param<PCSTR>>(
            short: P0,
            long: Option<&mut [u8]>,
            transaction: HANDLE,
        ) -> u32;

        #[requires(match long { None => true, Some(b) => (*b)@.len() <= u32::MAX@ })]
        #[ensures(match long {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                ((^b)@.len() > 0 ==> result@ != (^b)@.len()) &&
                (0 < result@ && result@ < (^b)@.len() ==>
                    (^b)@[result@]@ == 0 &&
                    (forall<i: Int> 0 <= i && i < result@ ==> (^b)@[i]@ != 0)),
        })]
        unsafe fn GetLongPathNameTransactedW<P0: Param<PCWSTR>>(
            short: P0,
            long: Option<&mut [u16]>,
            transaction: HANDLE,
        ) -> u32;

        #[requires(part == None)]
        #[requires(match buffer { None => true, Some(b) => (*b)@.len() <= u32::MAX@ })]
        #[ensures(match buffer {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                ((^b)@.len() > 0 ==> result@ != (^b)@.len()) &&
                (0 < result@ && result@ < (^b)@.len() ==>
                    (^b)@[result@]@ == 0 &&
                    (forall<i: Int> 0 <= i && i < result@ ==> (^b)@[i]@ != 0)),
        })]
        unsafe fn SearchPathA<P0: Param<PCSTR>, P1: Param<PCSTR>, P2: Param<PCSTR>>(
            path: P0,
            file: P1,
            extension: P2,
            buffer: Option<&mut [u8]>,
            part: Option<*mut PSTR>,
        ) -> u32;

        #[requires(part == None)]
        #[requires(match buffer { None => true, Some(b) => (*b)@.len() <= u32::MAX@ })]
        #[ensures(match buffer {
            None => true,
            Some(b) => (^b)@.len() == (*b)@.len() &&
                ((^b)@.len() > 0 ==> result@ != (^b)@.len()) &&
                (0 < result@ && result@ < (^b)@.len() ==>
                    (^b)@[result@]@ == 0 &&
                    (forall<i: Int> 0 <= i && i < result@ ==> (^b)@[i]@ != 0)),
        })]
        unsafe fn SearchPathW<P0: Param<PCWSTR>, P1: Param<PCWSTR>, P2: Param<PCWSTR>>(
            path: P0,
            file: P1,
            extension: P2,
            buffer: Option<&mut [u16]>,
            part: Option<*mut PWSTR>,
        ) -> u32;
    }
}
