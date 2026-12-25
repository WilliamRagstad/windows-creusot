win32_spec! {
    mod windows.Win32.System.Pipes {
        #[requires(instances@ > 0)]
        #[ensures(match result { Ok(h) => !h.0.is_null_logic() && h.0.addr_logic() != usize::MAX, Err(_) => true })]
        #[ensures(instances@ > PIPE_UNLIMITED_INSTANCES@ ==> match result { Ok(_) => false, Err(_) => true })]
        unsafe fn CreateNamedPipeA<P0: Param<PCSTR>>(
            name: P0,
            open_mode: FILE_FLAGS_AND_ATTRIBUTES,
            pipe_mode: NAMED_PIPE_MODE,
            instances: u32,
            output_size: u32,
            input_size: u32,
            timeout: u32,
            attributes: Option<*const SECURITY_ATTRIBUTES>,
        ) -> WinResult<HANDLE>;

        // The wide binding returns a raw HANDLE including the failure sentinel.
        #[requires(instances@ > 0)]
        #[ensures(!result.0.is_null_logic())]
        #[ensures(instances@ > PIPE_UNLIMITED_INSTANCES@ ==> result.0.addr_logic() == usize::MAX)]
        unsafe fn CreateNamedPipeW<P0: Param<PCWSTR>>(
            name: P0,
            open_mode: FILE_FLAGS_AND_ATTRIBUTES,
            pipe_mode: NAMED_PIPE_MODE,
            instances: u32,
            output_size: u32,
            input_size: u32,
            timeout: u32,
            attributes: Option<*const SECURITY_ATTRIBUTES>,
        ) -> HANDLE;
    }
}
