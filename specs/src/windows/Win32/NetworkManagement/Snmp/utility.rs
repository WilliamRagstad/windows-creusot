win32_spec! {
    mod windows.Win32.NetworkManagement.Snmp {
        #[requires(!poctets1.is_null_logic()
            && poctets1.addr_logic()@ % 4 == 0
            && poctets1.addr_logic()@ + 8 + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!poctets2.is_null_logic()
            && poctets2.addr_logic()@ % 4 == 0
            && poctets2.addr_logic()@ + 8 + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[ensures(poctets1 == poctets2 ==> result@ == 0)]
        unsafe fn SnmpUtilOctetsCmp(
            poctets1: *mut AsnOctetString,
            poctets2: *mut AsnOctetString,
        ) -> i32;

        #[requires(!poctets1.is_null_logic()
            && poctets1.addr_logic()@ % 4 == 0
            && poctets1.addr_logic()@ + 8 + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!poctets2.is_null_logic()
            && poctets2.addr_logic()@ % 4 == 0
            && poctets2.addr_logic()@ + 8 + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[ensures(poctets1 == poctets2 ==> result@ == 0)]
        unsafe fn SnmpUtilOctetsNCmp(
            poctets1: *mut AsnOctetString,
            poctets2: *mut AsnOctetString,
            nchars: u32,
        ) -> i32;

        #[requires(!poid1.is_null_logic()
            && poid1.addr_logic()@ % 4 == 0
            && poid1.addr_logic()@ + 4 + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!poid2.is_null_logic()
            && poid2.addr_logic()@ % 4 == 0
            && poid2.addr_logic()@ + 4 + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[ensures(poid1 == poid2 ==> result@ == 0)]
        unsafe fn SnmpUtilOidCmp(
            poid1: *mut AsnObjectIdentifier,
            poid2: *mut AsnObjectIdentifier,
        ) -> i32;

        #[requires(!poid1.is_null_logic()
            && poid1.addr_logic()@ % 4 == 0
            && poid1.addr_logic()@ + 4 + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!poid2.is_null_logic()
            && poid2.addr_logic()@ % 4 == 0
            && poid2.addr_logic()@ + 4 + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(nsubids@ <= 128)]
        #[ensures(poid1 == poid2 ==> result@ == 0)]
        unsafe fn SnmpUtilOidNCmp(
            poid1: *mut AsnObjectIdentifier,
            poid2: *mut AsnObjectIdentifier,
            nsubids: u32,
        ) -> i32;
    }
}
