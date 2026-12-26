win32_spec! {
    mod windows.Win32.Security.Authorization.UI {
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn CreateSecurityPage<P0: windows::core::Param<ISecurityInformation>>(
            psi: P0,
        ) -> windows::core::Result<UI::Controls::HPROPSHEETPAGE>;
    }
}
