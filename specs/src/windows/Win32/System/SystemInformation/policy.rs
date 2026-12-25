win32_spec! {
    mod windows.Win32.System.SystemInformation {
        /// AlwaysOff, AlwaysOn, OptIn or OptOut. The enum count is excluded.
        #[ensures(0 <= result.0@ && result.0@ <= 3)]
        unsafe fn GetSystemDEPPolicy() -> DEP_SYSTEM_POLICY_TYPE;
    }
}
