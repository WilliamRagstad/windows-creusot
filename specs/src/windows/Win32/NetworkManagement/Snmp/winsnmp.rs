win32_spec! {
    mod windows.Win32.NetworkManagement.Snmp {
        #[requires(session@ != 0)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpCancelMsg(session: isize, reqid: i32) -> u32;

        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpCleanup() -> u32;

        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpCleanupEx() -> u32;

        #[ensures(result@ == 0 || result@ == 1)]
        #[ensures(session@ == 0 ==> result@ == 0)]
        unsafe fn SnmpClose(session: isize) -> u32;

        #[requires(!string.is_null_logic()
            && string.addr_logic()@ % (usize::BITS@ / 8) == 0
            && string.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(context@ != 0)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpContextToStr(context: isize, string: *mut smiOCTETS) -> u32;

        #[ensures(vbl@ == 0 ==> result@ == 0)]
        unsafe fn SnmpCountVbl(vbl: isize) -> u32;

        // Zero selects GETNEXT. The obsolete v1 trap tag 0xa4 is not a creation mode.
        #[requires(pdu_type.0@ == 0 || (160 <= pdu_type.0@ && pdu_type.0@ <= 167 && pdu_type.0@ != 164))]
        #[requires(0 <= error_status@ && 0 <= error_index@)]
        #[requires(pdu_type.0@ != 165 ==> error_status@ <= 18)]
        #[ensures(session@ == 0 ==> result@ == 0)]
        unsafe fn SnmpCreatePdu(
            session: isize,
            pdu_type: SNMP_PDU_TYPE,
            request_id: i32,
            error_status: i32,
            error_index: i32,
            varbindlist: isize,
        ) -> isize;

        // When a callback is supplied, the window need not be present.
        #[ensures(match fcallback { Some(_) => true, None => hwnd.0.is_null_logic() ==> result@ == 0 })]
        unsafe fn SnmpCreateSession(
            hwnd: Foundation::HWND,
            wmsg: u32,
            fcallback: SNMPAPI_CALLBACK,
            lpclientdata: *mut core::ffi::c_void,
        ) -> isize;

        // Null name creates an empty list. Omit the ignored value in that case.
        #[requires(name.addr_logic()@ % (usize::BITS@ / 8) == 0
            && name.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(value.addr_logic()@ % (usize::BITS@ / 8) == 0
            && value.addr_logic()@ + 3 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(name.is_null_logic() ==> value.is_null_logic())]
        #[ensures(session@ == 0 ==> result@ == 0)]
        unsafe fn SnmpCreateVbl(
            session: isize,
            name: *mut smiOID,
            value: *mut smiVALUE,
        ) -> isize;

        // Success returns a byte count.
        #[requires(!srcentity.is_null_logic()
            && srcentity.addr_logic()@ % (usize::BITS@ / 8) == 0
            && srcentity.addr_logic()@ + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!dstentity.is_null_logic()
            && dstentity.addr_logic()@ % (usize::BITS@ / 8) == 0
            && dstentity.addr_logic()@ + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!context.is_null_logic()
            && context.addr_logic()@ % (usize::BITS@ / 8) == 0
            && context.addr_logic()@ + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!pdu.is_null_logic()
            && pdu.addr_logic()@ % (usize::BITS@ / 8) == 0
            && pdu.addr_logic()@ + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!msgbufdesc.is_null_logic()
            && msgbufdesc.addr_logic()@ % (usize::BITS@ / 8) == 0
            && msgbufdesc.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(srcentity.addr_logic() != dstentity.addr_logic()
            && srcentity.addr_logic() != context.addr_logic()
            && srcentity.addr_logic() != pdu.addr_logic()
            && srcentity.addr_logic() != msgbufdesc.addr_logic()
            && srcentity.addr_logic()@ != msgbufdesc.addr_logic()@ + (usize::BITS@ / 8))]
        #[requires(dstentity.addr_logic() != context.addr_logic()
            && dstentity.addr_logic() != pdu.addr_logic()
            && dstentity.addr_logic() != msgbufdesc.addr_logic()
            && dstentity.addr_logic()@ != msgbufdesc.addr_logic()@ + (usize::BITS@ / 8))]
        #[requires(context.addr_logic() != pdu.addr_logic()
            && context.addr_logic() != msgbufdesc.addr_logic()
            && context.addr_logic()@ != msgbufdesc.addr_logic()@ + (usize::BITS@ / 8))]
        #[requires(pdu.addr_logic() != msgbufdesc.addr_logic()
            && pdu.addr_logic()@ != msgbufdesc.addr_logic()@ + (usize::BITS@ / 8))]
        #[ensures(session@ == 0 ==> result@ == 0)]
        unsafe fn SnmpDecodeMsg(
            session: isize,
            srcentity: *mut isize,
            dstentity: *mut isize,
            context: *mut isize,
            pdu: *mut isize,
            msgbufdesc: *mut smiOCTETS,
        ) -> u32;

        #[ensures(result@ == 0 || result@ == 1)]
        #[ensures(index@ == 0 ==> result@ == 0)]
        #[ensures(vbl@ == 0 ==> result@ == 0)]
        unsafe fn SnmpDeleteVb(vbl: isize, index: u32) -> u32;

        #[ensures((session@ == 0 || pdu@ == 0) ==> result@ == 0)]
        unsafe fn SnmpDuplicatePdu(session: isize, pdu: isize) -> isize;

        #[ensures((session@ == 0 || vbl@ == 0) ==> result@ == 0)]
        unsafe fn SnmpDuplicateVbl(session: isize, vbl: isize) -> isize;

        // Success returns a byte count.
        #[requires(!msgbufdesc.is_null_logic()
            && msgbufdesc.addr_logic()@ % (usize::BITS@ / 8) == 0
            && msgbufdesc.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(srcentity@ != 0 && dstentity@ != 0 && context@ != 0 && pdu@ != 0)]
        #[ensures(session@ == 0 ==> result@ == 0)]
        unsafe fn SnmpEncodeMsg(
            session: isize,
            srcentity: isize,
            dstentity: isize,
            context: isize,
            pdu: isize,
            msgbufdesc: *mut smiOCTETS,
        ) -> u32;

        #[requires(0 < (*string)@.len() && (*string)@.len() <= u32::MAX@)]
        #[ensures((^string)@.len() == (*string)@.len())]
        #[ensures(result@ <= (^string)@.len())]
        #[ensures(result@ > 0 ==> (^string)@[result@ - 1]@ == 0)]
        #[ensures(forall<i: Int> 0 <= i && i < result@ - 1 ==> (^string)@[i]@ != 0)]
        #[ensures(entity@ == 0 ==> result@ == 0)]
        unsafe fn SnmpEntityToStr(entity: isize, string: &mut [u8]) -> u32;

        #[ensures(result@ == 0 || result@ == 1)]
        #[ensures(context@ == 0 ==> result@ == 0)]
        unsafe fn SnmpFreeContext(context: isize) -> u32;

        // Variable-length OCTETS, BITS, OID, IPADDR, OPAQUE or NSAPADDR, owned by WinSNMP.
        #[requires(!descriptor.is_null_logic()
            && descriptor.addr_logic()@ % (usize::BITS@ / 8) == 0
            && descriptor.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(syntax@ == 3 || syntax@ == 4 || syntax@ == 6 || syntax@ == 64 || syntax@ == 68 || syntax@ == 69)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpFreeDescriptor(syntax: u32, descriptor: *mut smiOCTETS) -> u32;

        #[ensures(result@ == 0 || result@ == 1)]
        #[ensures(entity@ == 0 ==> result@ == 0)]
        unsafe fn SnmpFreeEntity(entity: isize) -> u32;

        #[ensures(result@ == 0 || result@ == 1)]
        #[ensures(pdu@ == 0 ==> result@ == 0)]
        unsafe fn SnmpFreePdu(pdu: isize) -> u32;

        #[ensures(result@ == 0 || result@ == 1)]
        #[ensures(vbl@ == 0 ==> result@ == 0)]
        unsafe fn SnmpFreeVbl(vbl: isize) -> u32;

        #[requires(pdu_type.addr_logic()@ % 4 == 0 && pdu_type.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(request_id.addr_logic()@ % 4 == 0 && request_id.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(error_status.addr_logic()@ % 4 == 0 && error_status.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(error_index.addr_logic()@ % 4 == 0 && error_index.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(varbindlist.addr_logic()@ % (usize::BITS@ / 8) == 0
            && varbindlist.addr_logic()@ + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(pdu@ != 0)]
        #[requires(!pdu_type.is_null_logic() ==>
            (request_id.is_null_logic() || pdu_type.addr_logic() != request_id.addr_logic())
            && (error_status.is_null_logic() || pdu_type.addr_logic() != error_status.addr_logic())
            && (error_index.is_null_logic() || pdu_type.addr_logic() != error_index.addr_logic())
            && (varbindlist.is_null_logic() || pdu_type.addr_logic()@ + 4 <= varbindlist.addr_logic()@
                || varbindlist.addr_logic()@ + (usize::BITS@ / 8) <= pdu_type.addr_logic()@))]
        #[requires(!request_id.is_null_logic() ==>
            (error_status.is_null_logic() || request_id.addr_logic() != error_status.addr_logic())
            && (error_index.is_null_logic() || request_id.addr_logic() != error_index.addr_logic())
            && (varbindlist.is_null_logic() || request_id.addr_logic()@ + 4 <= varbindlist.addr_logic()@
                || varbindlist.addr_logic()@ + (usize::BITS@ / 8) <= request_id.addr_logic()@))]
        #[requires(!error_status.is_null_logic() ==>
            (error_index.is_null_logic() || error_status.addr_logic() != error_index.addr_logic())
            && (varbindlist.is_null_logic() || error_status.addr_logic()@ + 4 <= varbindlist.addr_logic()@
                || varbindlist.addr_logic()@ + (usize::BITS@ / 8) <= error_status.addr_logic()@))]
        #[requires(!error_index.is_null_logic() ==>
            (varbindlist.is_null_logic() || error_index.addr_logic()@ + 4 <= varbindlist.addr_logic()@
                || varbindlist.addr_logic()@ + (usize::BITS@ / 8) <= error_index.addr_logic()@))]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpGetPduData(
            pdu: isize,
            pdu_type: *mut SNMP_PDU_TYPE,
            request_id: *mut i32,
            error_status: *mut SNMP_ERROR,
            error_index: *mut i32,
            varbindlist: *mut isize,
        ) -> u32;

        #[requires(!nretransmitmode.is_null_logic()
            && nretransmitmode.addr_logic()@ % 4 == 0
            && nretransmitmode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpGetRetransmitMode(nretransmitmode: *mut SNMP_STATUS) -> u32;

        #[requires(npolicyretry.addr_logic()@ % 4 == 0 && npolicyretry.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(nactualretry.addr_logic()@ % 4 == 0 && nactualretry.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(npolicyretry != nactualretry)]
        #[requires(hentity@ != 0)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpGetRetry(
            hentity: isize,
            npolicyretry: *mut u32,
            nactualretry: *mut u32,
        ) -> u32;

        #[requires(npolicytimeout.addr_logic()@ % 4 == 0
            && npolicytimeout.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(nactualtimeout.addr_logic()@ % 4 == 0
            && nactualtimeout.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(npolicytimeout != nactualtimeout)]
        #[requires(hentity@ != 0)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpGetTimeout(
            hentity: isize,
            npolicytimeout: *mut u32,
            nactualtimeout: *mut u32,
        ) -> u32;

        #[requires(!ntranslatemode.is_null_logic()
            && ntranslatemode.addr_logic()@ % 4 == 0
            && ntranslatemode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpGetTranslateMode(ntranslatemode: *mut SNMP_API_TRANSLATE_MODE) -> u32;

        #[requires(!name.is_null_logic()
            && name.addr_logic()@ % (usize::BITS@ / 8) == 0
            && name.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!value.is_null_logic()
            && value.addr_logic()@ % (usize::BITS@ / 8) == 0
            && value.addr_logic()@ + 3 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(name.addr_logic()@ + 2 * (usize::BITS@ / 8) <= value.addr_logic()@
            || value.addr_logic()@ + 3 * (usize::BITS@ / 8) <= name.addr_logic()@)]
        #[ensures(result@ == 0 || result@ == 1)]
        #[ensures(index@ == 0 ==> result@ == 0)]
        #[ensures(vbl@ == 0 ==> result@ == 0)]
        unsafe fn SnmpGetVb(
            vbl: isize,
            index: u32,
            name: *mut smiOID,
            value: *mut smiVALUE,
        ) -> u32;

        #[requires(!vendorinfo.is_null_logic()
            && vendorinfo.addr_logic()@ % 4 == 0
            && vendorinfo.addr_logic()@ + 196 <= usize::MAX@ + 1)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpGetVendorInfo(vendorinfo: *mut smiVENDORINFO) -> u32;

        #[ensures(result@ == 0 || result@ == 1)]
        #[ensures(lstatus.0@ > 1 ==> result@ == 0)]
        #[ensures(hentity@ == 0 ==> result@ == 0)]
        unsafe fn SnmpListen(hentity: isize, lstatus: SNMP_STATUS) -> u32;

        #[requires(!xoid.is_null_logic()
            && xoid.addr_logic()@ % (usize::BITS@ / 8) == 0
            && xoid.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!yoid.is_null_logic()
            && yoid.addr_logic()@ % (usize::BITS@ / 8) == 0
            && yoid.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!comparison.is_null_logic()
            && comparison.addr_logic()@ % 4 == 0
            && comparison.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(maxlen@ < 128)]
        #[requires(comparison.addr_logic()@ + 4 <= xoid.addr_logic()@
            || xoid.addr_logic()@ + 2 * (usize::BITS@ / 8) <= comparison.addr_logic()@)]
        #[requires(comparison.addr_logic()@ + 4 <= yoid.addr_logic()@
            || yoid.addr_logic()@ + 2 * (usize::BITS@ / 8) <= comparison.addr_logic()@)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpOidCompare(
            xoid: *mut smiOID,
            yoid: *mut smiOID,
            maxlen: u32,
            comparison: *mut i32,
        ) -> u32;

        #[requires(!srcoid.is_null_logic()
            && srcoid.addr_logic()@ % (usize::BITS@ / 8) == 0
            && srcoid.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!dstoid.is_null_logic()
            && dstoid.addr_logic()@ % (usize::BITS@ / 8) == 0
            && dstoid.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(srcoid.addr_logic()@ + 2 * (usize::BITS@ / 8) <= dstoid.addr_logic()@
            || dstoid.addr_logic()@ + 2 * (usize::BITS@ / 8) <= srcoid.addr_logic()@)]
        #[ensures(result@ <= 128)]
        unsafe fn SnmpOidCopy(srcoid: *mut smiOID, dstoid: *mut smiOID) -> u32;

        #[requires(!srcoid.is_null_logic()
            && srcoid.addr_logic()@ % (usize::BITS@ / 8) == 0
            && srcoid.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(0 < (*string)@.len() && (*string)@.len() <= u32::MAX@)]
        #[ensures((^string)@.len() == (*string)@.len())]
        #[ensures(result@ <= (^string)@.len())]
        #[ensures(result@ > 0 ==> (^string)@[result@ - 1]@ == 0)]
        #[ensures(result@ <= 1408)]
        #[ensures(forall<i: Int> 0 <= i && i < result@ - 1 ==>
            ((48 <= (^string)@[i]@ && (^string)@[i]@ <= 57) || (^string)@[i]@ == 46))]
        unsafe fn SnmpOidToStr(srcoid: *const smiOID, string: &mut [u8]) -> u32;

        #[ensures(hwnd.0.is_null_logic() ==> result@ == 0)]
        unsafe fn SnmpOpen(hwnd: Foundation::HWND, wmsg: u32) -> isize;

        #[requires(!srcentity.is_null_logic()
            && srcentity.addr_logic()@ % (usize::BITS@ / 8) == 0
            && srcentity.addr_logic()@ + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!dstentity.is_null_logic()
            && dstentity.addr_logic()@ % (usize::BITS@ / 8) == 0
            && dstentity.addr_logic()@ + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!context.is_null_logic()
            && context.addr_logic()@ % (usize::BITS@ / 8) == 0
            && context.addr_logic()@ + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(!pdu.is_null_logic()
            && pdu.addr_logic()@ % (usize::BITS@ / 8) == 0
            && pdu.addr_logic()@ + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(srcentity.addr_logic() != dstentity.addr_logic()
            && srcentity.addr_logic() != context.addr_logic()
            && srcentity.addr_logic() != pdu.addr_logic())]
        #[requires(dstentity.addr_logic() != context.addr_logic()
            && dstentity.addr_logic() != pdu.addr_logic())]
        #[requires(context.addr_logic() != pdu.addr_logic())]
        #[requires(session@ != 0)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpRecvMsg(
            session: isize,
            srcentity: *mut isize,
            dstentity: *mut isize,
            context: *mut isize,
            pdu: *mut isize,
        ) -> u32;

        #[requires(notification.addr_logic()@ % (usize::BITS@ / 8) == 0
            && notification.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(state.0@ <= 1)]
        #[requires(session@ != 0)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpRegister(
            session: isize,
            srcentity: isize,
            dstentity: isize,
            context: isize,
            notification: *mut smiOID,
            state: SNMP_STATUS,
        ) -> u32;

        #[requires(session@ != 0 && srcentity@ != 0 && dstentity@ != 0 && context@ != 0 && pdu@ != 0)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpSendMsg(
            session: isize,
            srcentity: isize,
            dstentity: isize,
            context: isize,
            pdu: isize,
        ) -> u32;

        #[requires(pdu_type.addr_logic()@ % 4 == 0 && pdu_type.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(request_id.addr_logic()@ % 4 == 0 && request_id.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(non_repeaters.addr_logic()@ % 4 == 0
            && non_repeaters.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(max_repetitions.addr_logic()@ % 4 == 0
            && max_repetitions.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(varbindlist.addr_logic()@ % (usize::BITS@ / 8) == 0
            && varbindlist.addr_logic()@ + (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(pdu@ != 0)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpSetPduData(
            pdu: isize,
            pdu_type: *const i32,
            request_id: *const i32,
            non_repeaters: *const i32,
            max_repetitions: *const i32,
            varbindlist: *const isize,
        ) -> u32;

        #[requires(nport@ <= u16::MAX@)]
        #[requires(hentity@ != 0)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpSetPort(hentity: isize, nport: u32) -> u32;

        #[ensures(result@ == 0 || result@ == 1)]
        #[ensures(nretransmitmode.0@ > 1 ==> result@ == 0)]
        unsafe fn SnmpSetRetransmitMode(nretransmitmode: SNMP_STATUS) -> u32;

        #[requires(hentity@ != 0)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpSetRetry(hentity: isize, npolicyretry: u32) -> u32;

        #[requires(hentity@ != 0)]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpSetTimeout(hentity: isize, npolicytimeout: u32) -> u32;

        #[ensures(result@ == 0 || result@ == 1)]
        #[ensures(ntranslatemode.0@ > 2 ==> result@ == 0)]
        unsafe fn SnmpSetTranslateMode(ntranslatemode: SNMP_API_TRANSLATE_MODE) -> u32;

        // Index zero appends. A positive index selects an existing one-based entry.
        #[requires(name.addr_logic()@ % (usize::BITS@ / 8) == 0
            && name.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(value.addr_logic()@ % (usize::BITS@ / 8) == 0
            && value.addr_logic()@ + 3 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[requires(name.is_null_logic() ==> index@ > 0 && !value.is_null_logic())]
        #[ensures(index@ != 0 ==> result@ == 0 || result == index)]
        #[ensures(vbl@ == 0 ==> result@ == 0)]
        unsafe fn SnmpSetVb(
            vbl: isize,
            index: u32,
            name: *mut smiOID,
            value: *mut smiVALUE,
        ) -> u32;

        #[requires(!nmajorversion.is_null_logic()
            && nmajorversion.addr_logic()@ % 4 == 0
            && nmajorversion.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(!nminorversion.is_null_logic()
            && nminorversion.addr_logic()@ % 4 == 0
            && nminorversion.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(!nlevel.is_null_logic()
            && nlevel.addr_logic()@ % 4 == 0
            && nlevel.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(!ntranslatemode.is_null_logic()
            && ntranslatemode.addr_logic()@ % 4 == 0
            && ntranslatemode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(!nretransmitmode.is_null_logic()
            && nretransmitmode.addr_logic()@ % 4 == 0
            && nretransmitmode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(nmajorversion.addr_logic() != nminorversion.addr_logic()
            && nmajorversion.addr_logic() != nlevel.addr_logic()
            && nmajorversion.addr_logic() != ntranslatemode.addr_logic()
            && nmajorversion.addr_logic() != nretransmitmode.addr_logic())]
        #[requires(nminorversion.addr_logic() != nlevel.addr_logic()
            && nminorversion.addr_logic() != ntranslatemode.addr_logic()
            && nminorversion.addr_logic() != nretransmitmode.addr_logic())]
        #[requires(nlevel.addr_logic() != ntranslatemode.addr_logic()
            && nlevel.addr_logic() != nretransmitmode.addr_logic())]
        #[requires(ntranslatemode.addr_logic() != nretransmitmode.addr_logic())]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpStartup(
            nmajorversion: *mut u32,
            nminorversion: *mut u32,
            nlevel: *mut u32,
            ntranslatemode: *mut SNMP_API_TRANSLATE_MODE,
            nretransmitmode: *mut SNMP_STATUS,
        ) -> u32;

        #[requires(!nmajorversion.is_null_logic()
            && nmajorversion.addr_logic()@ % 4 == 0
            && nmajorversion.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(!nminorversion.is_null_logic()
            && nminorversion.addr_logic()@ % 4 == 0
            && nminorversion.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(!nlevel.is_null_logic()
            && nlevel.addr_logic()@ % 4 == 0
            && nlevel.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(!ntranslatemode.is_null_logic()
            && ntranslatemode.addr_logic()@ % 4 == 0
            && ntranslatemode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(!nretransmitmode.is_null_logic()
            && nretransmitmode.addr_logic()@ % 4 == 0
            && nretransmitmode.addr_logic()@ + 4 <= usize::MAX@ + 1)]
        #[requires(nmajorversion.addr_logic() != nminorversion.addr_logic()
            && nmajorversion.addr_logic() != nlevel.addr_logic()
            && nmajorversion.addr_logic() != ntranslatemode.addr_logic()
            && nmajorversion.addr_logic() != nretransmitmode.addr_logic())]
        #[requires(nminorversion.addr_logic() != nlevel.addr_logic()
            && nminorversion.addr_logic() != ntranslatemode.addr_logic()
            && nminorversion.addr_logic() != nretransmitmode.addr_logic())]
        #[requires(nlevel.addr_logic() != ntranslatemode.addr_logic()
            && nlevel.addr_logic() != nretransmitmode.addr_logic())]
        #[requires(ntranslatemode.addr_logic() != nretransmitmode.addr_logic())]
        #[ensures(result@ == 0 || result@ == 1)]
        unsafe fn SnmpStartupEx(
            nmajorversion: *mut u32,
            nminorversion: *mut u32,
            nlevel: *mut u32,
            ntranslatemode: *mut SNMP_API_TRANSLATE_MODE,
            nretransmitmode: *mut SNMP_STATUS,
        ) -> u32;

        #[requires(!string.is_null_logic()
            && string.addr_logic()@ % (usize::BITS@ / 8) == 0
            && string.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[ensures(session@ == 0 ==> result@ == 0)]
        unsafe fn SnmpStrToContext(session: isize, string: *mut smiOCTETS) -> isize;

        #[ensures(session@ == 0 ==> result@ == 0)]
        unsafe fn SnmpStrToEntity<P1: windows::core::Param<windows::core::PCSTR>>(
            session: isize,
            string: P1,
        ) -> isize;

        #[requires(!dstoid.is_null_logic()
            && dstoid.addr_logic()@ % (usize::BITS@ / 8) == 0
            && dstoid.addr_logic()@ + 2 * (usize::BITS@ / 8) <= usize::MAX@ + 1)]
        #[ensures(result@ <= 128)]
        unsafe fn SnmpStrToOid<P0: windows::core::Param<windows::core::PCSTR>>(
            string: P0,
            dstoid: *mut smiOID,
        ) -> u32;
    }
}
