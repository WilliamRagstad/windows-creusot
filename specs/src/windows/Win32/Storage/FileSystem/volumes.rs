win32_spec! {
    mod windows.Win32.Storage.FileSystem {
        // U+005C is the Windows backslash separator in UTF-16 and the ANSI byte string.
        #[requires(0 < (*mount)@.len() && (*mount)@.len() <= u32::MAX@)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        #[ensures((^mount)@.len() == (*mount)@.len())]
        #[ensures(match result {
            Ok(_) => exists<i: Int> 0 < i && i < (^mount)@.len() && (^mount)@[i]@ == 0
                && (forall<j: Int> 0 <= j && j < i ==> (^mount)@[j]@ != 0),
            Err(_) => true,
        })]
        unsafe fn FindFirstVolumeMountPointA<P0: Param<PCSTR>>(
            root: P0,
            mount: &mut [u8],
        ) -> WinResult<HANDLE>;

        #[requires(0 < (*mount)@.len() && (*mount)@.len() <= u32::MAX@)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        #[ensures((^mount)@.len() == (*mount)@.len())]
        #[ensures(match result {
            Ok(_) => exists<i: Int> 0 < i && i < (^mount)@.len() && (^mount)@[i]@ == 0
                && (forall<j: Int> 0 <= j && j < i ==> (^mount)@[j]@ != 0),
            Err(_) => true,
        })]
        unsafe fn FindFirstVolumeMountPointW<P0: Param<PCWSTR>>(
            root: P0,
            mount: &mut [u16],
        ) -> WinResult<HANDLE>;

        #[requires(0 < (*volume)@.len() && (*volume)@.len() <= u32::MAX@)]
        #[ensures((^volume)@.len() == (*volume)@.len())]
        #[ensures(match result {
            Ok(_) => exists<i: Int> 0 < i && i < (^volume)@.len() && (^volume)@[i]@ == 0
                && (^volume)@[0]@ == 0x005c && (^volume)@[i - 1]@ == 0x005c
                && (forall<j: Int> 0 <= j && j < i ==> (^volume)@[j]@ != 0),
            Err(_) => true,
        })]
        unsafe fn GetVolumeNameForVolumeMountPointA<P0: Param<PCSTR>>(
            mount: P0,
            volume: &mut [u8],
        ) -> WinResult<()>;

        #[requires(0 < (*volume)@.len() && (*volume)@.len() <= u32::MAX@)]
        #[ensures((^volume)@.len() == (*volume)@.len())]
        #[ensures(match result {
            Ok(_) => exists<i: Int> 0 < i && i < (^volume)@.len() && (^volume)@[i]@ == 0
                && (^volume)@[0]@ == 0x005c && (^volume)@[i - 1]@ == 0x005c
                && (forall<j: Int> 0 <= j && j < i ==> (^volume)@[j]@ != 0),
            Err(_) => true,
        })]
        unsafe fn GetVolumeNameForVolumeMountPointW<P0: Param<PCWSTR>>(
            mount: P0,
            volume: &mut [u16],
        ) -> WinResult<()>;

        #[requires(0 < (*volume)@.len() && (*volume)@.len() <= u32::MAX@)]
        #[ensures((^volume)@.len() == (*volume)@.len())]
        #[ensures(match result {
            Ok(_) => exists<i: Int> 0 < i && i < (^volume)@.len() && (^volume)@[i]@ == 0
                && (forall<j: Int> 0 <= j && j < i ==> (^volume)@[j]@ != 0),
            Err(_) => true,
        })]
        unsafe fn GetVolumePathNameA<P0: Param<PCSTR>>(path: P0, volume: &mut [u8]) -> WinResult<()>;

        #[requires(0 < (*volume)@.len() && (*volume)@.len() <= u32::MAX@)]
        #[ensures((^volume)@.len() == (*volume)@.len())]
        #[ensures(match result {
            Ok(_) => exists<i: Int> 0 < i && i < (^volume)@.len() && (^volume)@[i]@ == 0
                && (forall<j: Int> 0 <= j && j < i ==> (^volume)@[j]@ != 0),
            Err(_) => true,
        })]
        unsafe fn GetVolumePathNameW<P0: Param<PCWSTR>>(
            path: P0,
            volume: &mut [u16],
        ) -> WinResult<()>;

        #[requires(match buffer { Some(b) => 0 < (*b)@.len() && (*b)@.len() <= u32::MAX@, None => false })]
        #[ensures(match buffer {
            Some(b) => result@ <= (*b)@.len() && (^b)@.len() == (*b)@.len()
                && (result@ > 0 ==> exists<i: Int> 0 <= i && i < result@ && (^b)@[i]@ == 0),
            None => false,
        })]
        unsafe fn QueryDosDeviceA<P0: Param<PCSTR>>(device: P0, buffer: Option<&mut [u8]>) -> u32;

        #[requires(match buffer { Some(b) => 0 < (*b)@.len() && (*b)@.len() <= u32::MAX@, None => false })]
        #[ensures(match buffer {
            Some(b) => result@ <= (*b)@.len() && (^b)@.len() == (*b)@.len()
                && (result@ > 0 ==> exists<i: Int> 0 <= i && i < result@ && (^b)@[i]@ == 0),
            None => false,
        })]
        unsafe fn QueryDosDeviceW<P0: Param<PCWSTR>>(device: P0, buffer: Option<&mut [u16]>) -> u32;
    }
}
