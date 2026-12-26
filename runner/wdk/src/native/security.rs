use super::*;
use std::ptr::null_mut;
use windows::Win32::Security::*;

const AUTHORITY: SID_IDENTIFIER_AUTHORITY = SID_IDENTIFIER_AUTHORITY {
    Value: [0, 0, 0, 0, 0, 5],
};

/// Only allocations returned by RtlAllocateAndInitializeSid use this owner.
struct OwnedSid(PSID);
impl Drop for OwnedSid {
    fn drop(&mut self) {
        unsafe { fs::RtlFreeSid(self.0) };
    }
}

pub(super) fn exercise(c: &mut Calls) {
    for count in 0..=15u8 {
        let n = 8 + 4 * u32::from(count);
        assert_eq!(call!(c, fs::RtlLengthRequiredSid(count.into())), n);
        // Space for the header, fifteen DWORDs and an independent guard word.
        let mut words = [0u32; 18];
        words[17] = 0xabcdef01;
        let sid = PSID(words.as_mut_ptr().cast());
        assert_eq!(
            call!(c, fs::RtlInitializeSid(sid, &AUTHORITY, count)),
            STATUS_SUCCESS
        );
        let location = call!(c, fs::RtlSubAuthorityCountSid(sid));
        assert_eq!(location.addr(), sid.0.addr() + 1);
        assert_eq!(unsafe { *location }, count);
        let authority = call!(c, fs::RtlIdentifierAuthoritySid(sid));
        assert_eq!(authority.addr(), sid.0.addr() + 2);
        assert_eq!(unsafe { *authority }, AUTHORITY);
        for i in 0..count {
            let item = call!(c, fs::RtlSubAuthoritySid(sid, i.into()));
            assert_eq!(item.addr(), sid.0.addr() + 8 + 4 * usize::from(i));
            // Each index is strictly below the initialized count.
            unsafe { item.write(u32::from(i) + 1) };
        }
        assert_eq!(call!(c, fs::RtlLengthSid(sid)), n);
        assert_ne!(call!(c, fs::RtlEqualSid(sid, sid)), 0);
        let mut copy = [0u32; 18];
        let dest = PSID(copy.as_mut_ptr().cast());
        assert_eq!(
            call!(c, fs::RtlCopySid(7, dest, sid)),
            STATUS_BUFFER_TOO_SMALL
        );
        assert_eq!(call!(c, fs::RtlCopySid(68, dest, sid)), STATUS_SUCCESS);
        assert_eq!(&words[..n as usize / 4], &copy[..n as usize / 4]);
        assert_ne!(call!(c, fs::RtlEqualSid(dest, sid)), 0);
        if count > 0 {
            assert_ne!(call!(c, fs::RtlEqualPrefixSid(sid, sid)), 0);
            // Change only the last RID on the copied SID.
            let last = call!(c, fs::RtlSubAuthoritySid(dest, u32::from(count - 1)));
            assert_eq!(last.addr(), dest.0.addr() + n as usize - 4);
            unsafe { last.write(100) };
            assert_eq!(call!(c, fs::RtlEqualSid(dest, sid)), 0);
            assert_ne!(call!(c, fs::RtlEqualPrefixSid(dest, sid)), 0);
        }
        if count <= 8 {
            let mut out = PSID::default();
            let status = call!(
                c,
                fs::RtlAllocateAndInitializeSid(
                    &AUTHORITY, count, 1, 2, 3, 4, 5, 6, 7, 8, &mut out
                )
            );
            assert_eq!(status, STATUS_SUCCESS);
            assert!(!out.0.is_null());
            let owner = OwnedSid(out);
            assert_ne!(call!(c, fs::RtlEqualSid(owner.0, sid)), 0);
            if count == 2 {
                descriptors(c, owner.0, dest);
            }
        }
        assert_eq!(words[17], 0xabcdef01);
        assert_eq!(copy[17], 0);
    }
    let mut invalid = [0u32; 18];
    let sid = PSID(invalid.as_mut_ptr().cast());
    assert_eq!(
        call!(c, fs::RtlInitializeSid(sid, &AUTHORITY, 16)),
        STATUS_INVALID_PARAMETER
    );
}

fn descriptors(c: &mut Calls, owner: PSID, group: PSID) {
    // All descriptors, SIDs and ACLs here are local data. No descriptor is
    // applied to a process, handle, file or other system object.
    for revision in [2, 4] {
        let mut storage = [0u32; 16];
        let acl = storage.as_mut_ptr().cast::<ACL>();
        let length = size_of_val(&storage) as u32;
        assert_eq!(
            call!(c, fs::RtlCreateAcl(acl, length, revision)),
            STATUS_SUCCESS
        );
        let header = unsafe { *acl };
        assert_eq!(header.AclRevision as u32, revision);
        assert_eq!(header.AclSize as u32, length);
        assert_eq!(header.AceCount, 0);

        let mut desc = SECURITY_DESCRIPTOR::default();
        let sd = PSECURITY_DESCRIPTOR((&raw mut desc).cast());
        assert_eq!(
            call!(c, sys::RtlCreateSecurityDescriptor(sd, 0)),
            STATUS_UNKNOWN_REVISION
        );
        assert_eq!(
            call!(c, sys::RtlCreateSecurityDescriptor(sd, 1)),
            STATUS_SUCCESS
        );
        let initial = call!(c, sys::RtlLengthSecurityDescriptor(sd));
        assert!(initial >= 20);
        let (mut slot, mut present, mut inherited) = (null_mut(), 1, 0);
        assert_eq!(
            call!(
                c,
                fs::RtlGetSaclSecurityDescriptor(sd, &mut present, &mut slot, &mut inherited)
            ),
            STATUS_SUCCESS
        );
        assert_eq!(present, 0);
        for defaulted in [0, 1] {
            let mut returned = PSID::default();
            assert_eq!(
                call!(
                    c,
                    fs::RtlSetOwnerSecurityDescriptor(sd, Some(owner), defaulted)
                ),
                STATUS_SUCCESS
            );
            assert_eq!(
                call!(
                    c,
                    fs::RtlGetOwnerSecurityDescriptor(sd, &mut returned, &mut inherited)
                ),
                STATUS_SUCCESS
            );
            assert_eq!((returned, inherited != 0), (owner, defaulted != 0));
            assert_eq!(
                call!(
                    c,
                    fs::RtlSetGroupSecurityDescriptor(sd, Some(group), defaulted)
                ),
                STATUS_SUCCESS
            );
            assert_eq!(
                call!(
                    c,
                    fs::RtlGetGroupSecurityDescriptor(sd, &mut returned, &mut inherited)
                ),
                STATUS_SUCCESS
            );
            assert_eq!((returned, inherited != 0), (group, defaulted != 0));
            assert_eq!(
                call!(
                    c,
                    sys::RtlSetDaclSecurityDescriptor(sd, 1, Some(acl), defaulted)
                ),
                STATUS_SUCCESS
            );
            assert_eq!(
                call!(
                    c,
                    fs::RtlGetDaclSecurityDescriptor(sd, &mut present, &mut slot, &mut inherited)
                ),
                STATUS_SUCCESS
            );
            assert_eq!(
                (slot, present != 0, inherited != 0),
                (acl, true, defaulted != 0)
            );
            assert!(call!(c, sys::RtlLengthSecurityDescriptor(sd)) > initial);
        }
    }
}
