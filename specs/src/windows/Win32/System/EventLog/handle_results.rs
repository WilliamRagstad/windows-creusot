win32_spec! {
    mod windows.Win32.System.EventLog {
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn EvtCreateBookmark<P0: windows::core::Param<windows::core::PCWSTR>>(
            bookmarkxml: P0,
        ) -> windows::core::Result<EVT_HANDLE>;

        #[requires(flags@ <= 2)]
        #[requires(match valuepaths { Some(v) => flags@ == 0 && v@.len() <= u32::MAX@, None => true })]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn EvtCreateRenderContext(
            valuepaths: Option<&[windows::core::PCWSTR]>,
            flags: u32,
        ) -> windows::core::Result<EVT_HANDLE>;

        #[requires(flags@ == 0)]
        #[requires(eventmetadataenum.0@ != 0)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn EvtNextEventMetadata(
            eventmetadataenum: EVT_HANDLE,
            flags: u32,
        ) -> windows::core::Result<EVT_HANDLE>;

        #[requires(flags@ == 0)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn EvtOpenChannelConfig<P1: windows::core::Param<windows::core::PCWSTR>>(
            session: Option<EVT_HANDLE>,
            channelpath: P1,
            flags: u32,
        ) -> windows::core::Result<EVT_HANDLE>;

        #[requires(flags@ == 0)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn EvtOpenChannelEnum(
            session: Option<EVT_HANDLE>,
            flags: u32,
        ) -> windows::core::Result<EVT_HANDLE>;

        #[requires(flags@ == 0)]
        #[requires(publishermetadata.0@ != 0)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn EvtOpenEventMetadataEnum(
            publishermetadata: EVT_HANDLE,
            flags: u32,
        ) -> windows::core::Result<EVT_HANDLE>;

        #[requires(flags@ == 1 || flags@ == 2)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn EvtOpenLog<P1: windows::core::Param<windows::core::PCWSTR>>(
            session: Option<EVT_HANDLE>,
            path: P1,
            flags: u32,
        ) -> windows::core::Result<EVT_HANDLE>;

        #[requires(flags@ == 0)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn EvtOpenPublisherEnum(
            session: Option<EVT_HANDLE>,
            flags: u32,
        ) -> windows::core::Result<EVT_HANDLE>;

        #[requires(flags@ == 0)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn EvtOpenPublisherMetadata<
            P1: windows::core::Param<windows::core::PCWSTR>,
            P2: windows::core::Param<windows::core::PCWSTR>,
        >(
            session: Option<EVT_HANDLE>,
            publisherid: P1,
            logfilepath: P2,
            locale: u32,
            flags: u32,
        ) -> windows::core::Result<EVT_HANDLE>;

        #[requires(!login.is_null_logic())]
        #[requires(loginclass.0@ == 1)]
        #[requires(match timeout { Some(t) => t@ == 0, None => true })]
        #[requires(match flags { Some(f) => f@ == 0, None => true })]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn EvtOpenSession(
            loginclass: EVT_LOGIN_CLASS,
            login: *const core::ffi::c_void,
            timeout: Option<u32>,
            flags: Option<u32>,
        ) -> windows::core::Result<EVT_HANDLE>;

        #[requires((flags & 0x300u32) != 0x300u32 && (flags & 3u32) != 3u32)]
        #[requires((flags & 0x1303u32) == flags)]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn EvtQuery<
            P1: windows::core::Param<windows::core::PCWSTR>,
            P2: windows::core::Param<windows::core::PCWSTR>,
        >(
            session: Option<EVT_HANDLE>,
            path: P1,
            query: P2,
            flags: u32,
        ) -> windows::core::Result<EVT_HANDLE>;

        #[requires(1 <= (flags & 3u32)@ && (flags & 3u32)@ <= 3)]
        #[requires((flags & 3u32)@ == 3 ==> match bookmark { Some(h) => h.0@ != 0, None => false })]
        #[requires((flags & 0x11003u32) == flags)]
        #[requires((flags & 3u32)@ != 3 ==> bookmark == None)]
        #[requires(match callback {
            Some(_) => signalevent == None,
            None => match signalevent {
                Some(e) => !e.0.is_null_logic() && e.0.addr_logic() != usize::MAX,
                None => false,
            },
        })]
        #[ensures(match result { Ok(h) => !(h.0@ == 0), Err(_) => true })]
        unsafe fn EvtSubscribe<
            P2: windows::core::Param<windows::core::PCWSTR>,
            P3: windows::core::Param<windows::core::PCWSTR>,
        >(
            session: Option<EVT_HANDLE>,
            signalevent: Option<Foundation::HANDLE>,
            channelpath: P2,
            query: P3,
            bookmark: Option<EVT_HANDLE>,
            context: Option<*const core::ffi::c_void>,
            callback: EVT_SUBSCRIBE_CALLBACK,
            flags: u32,
        ) -> windows::core::Result<EVT_HANDLE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenBackupEventLogA<
            P0: windows::core::Param<windows::core::PCSTR>,
            P1: windows::core::Param<windows::core::PCSTR>,
        >(
            lpuncservername: P0,
            lpfilename: P1,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenBackupEventLogW<
            P0: windows::core::Param<windows::core::PCWSTR>,
            P1: windows::core::Param<windows::core::PCWSTR>,
        >(
            lpuncservername: P0,
            lpfilename: P1,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenEventLogA<
            P0: windows::core::Param<windows::core::PCSTR>,
            P1: windows::core::Param<windows::core::PCSTR>,
        >(
            lpuncservername: P0,
            lpsourcename: P1,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn OpenEventLogW<
            P0: windows::core::Param<windows::core::PCWSTR>,
            P1: windows::core::Param<windows::core::PCWSTR>,
        >(
            lpuncservername: P0,
            lpsourcename: P1,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn RegisterEventSourceA<
            P0: windows::core::Param<windows::core::PCSTR>,
            P1: windows::core::Param<windows::core::PCSTR>,
        >(
            lpuncservername: P0,
            lpsourcename: P1,
        ) -> windows::core::Result<Foundation::HANDLE>;

        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn RegisterEventSourceW<
            P0: windows::core::Param<windows::core::PCWSTR>,
            P1: windows::core::Param<windows::core::PCWSTR>,
        >(
            lpuncservername: P0,
            lpsourcename: P1,
        ) -> windows::core::Result<Foundation::HANDLE>;
    }
}
