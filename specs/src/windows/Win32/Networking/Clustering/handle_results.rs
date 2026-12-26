win32_spec! {
    mod windows.Win32.Networking.Clustering {
        #[requires(hgroup.0@ != 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn GetClusterGroupKey(
            hgroup: HGROUP,
            samdesired: u32,
        ) -> windows::core::Result<System::Registry::HKEY>;

        #[requires(hcluster.0@ != 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn GetClusterKey(
            hcluster: HCLUSTER,
            samdesired: u32,
        ) -> windows::core::Result<System::Registry::HKEY>;

        #[requires(hnetinterface.0@ != 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn GetClusterNetInterfaceKey(
            hnetinterface: HNETINTERFACE,
            samdesired: u32,
        ) -> windows::core::Result<System::Registry::HKEY>;

        #[requires(hnetwork.0@ != 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn GetClusterNetworkKey(
            hnetwork: HNETWORK,
            samdesired: u32,
        ) -> windows::core::Result<System::Registry::HKEY>;

        #[requires(hnode.0@ != 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn GetClusterNodeKey(
            hnode: HNODE,
            samdesired: u32,
        ) -> windows::core::Result<System::Registry::HKEY>;

        #[requires(hresource.0@ != 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn GetClusterResourceKey(
            hresource: HRESOURCE,
            samdesired: u32,
        ) -> windows::core::Result<System::Registry::HKEY>;

        #[requires(hcluster.0@ != 0)]
        #[ensures(match result {
            Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX),
            Err(_) => true,
        })]
        unsafe fn GetClusterResourceTypeKey<P1: windows::core::Param<windows::core::PCWSTR>>(
            hcluster: HCLUSTER,
            lpsztypename: P1,
            samdesired: u32,
        ) -> windows::core::Result<System::Registry::HKEY>;
    }
}
