win32_spec! {
    mod windows.Win32.System.SystemInformation {
        /// AlwaysOff, AlwaysOn, OptIn or OptOut. The enum count is excluded.
        #[ensures(DEPPolicyAlwaysOff.0@ <= result.0@ && result.0@ < DEPTotalPolicyCount.0@)]
        unsafe fn GetSystemDEPPolicy() -> DEP_SYSTEM_POLICY_TYPE;
    }
}
