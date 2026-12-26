"""Small system API profiles, with the exact forwarding forms on this pin."""
from projection_inputs import args

GATES = {"Win32_System_Diagnostics_Ceip", "Win32_System_Mapi", "Win32_System_PasswordManagement"}

PASSWORD = {
    "MSChapSrvChangePassword": [
        ("lmoldpresent", "u8"),
        ("lmoldowfpassword", "*const LM_OWF_PASSWORD"),
        ("lmnewowfpassword", "*const LM_OWF_PASSWORD"),
        ("ntoldowfpassword", "*const LM_OWF_PASSWORD"),
        ("ntnewowfpassword", "*const LM_OWF_PASSWORD"),
    ],
    "MSChapSrvChangePassword2": [
        ("newpasswordencryptedwitholdnt", "*const SAMPR_ENCRYPTED_USER_PASSWORD"),
        ("oldntowfpasswordencryptedwithnewnt", "*const ENCRYPTED_LM_OWF_PASSWORD"),
        ("lmpresent", "u8"),
        ("newpasswordencryptedwitholdlm", "*const SAMPR_ENCRYPTED_USER_PASSWORD"),
        ("oldlmowfpasswordencryptedwithnewlmornt", "*const ENCRYPTED_LM_OWF_PASSWORD"),
    ],
}


def clauses(gate, signature, body):
    code = " ".join(body.split())
    if gate == "Win32_System_Diagnostics_Ceip":
        if (signature == "unsafe fn CeipIsOptedIn() -> windows_core::BOOL" and code ==
                'windows_core::link!("kernel32.dll" "system" fn CeipIsOptedIn() -> windows_core::BOOL); '
                'unsafe { CeipIsOptedIn() }'):
            return [], ["match crate::projection::fixed_ceip_environment() { "
                        "Some((consent, available)) => (result.0@ != 0) == (consent && available), "
                        "None => true }"]
    elif gate == "Win32_System_Mapi":
        if (signature == "unsafe fn MAPIFreeBuffer(pv: *mut core::ffi::c_void) -> u32" and code ==
                'windows_core::link!("mapi32.dll" "system" fn MAPIFreeBuffer(pv : *mut core::ffi::c_void) -> u32); '
                'unsafe { MAPIFreeBuffer(pv as _) }'):
            return ["!pv.is_null_logic()"], ["result@ == SUCCESS_SUCCESS@ || result@ == MAPI_E_FAILURE@"]
    elif gate == "Win32_System_PasswordManagement":
        for name, fields in PASSWORD.items():
            public = [("servername", "P0"), ("username", "P1"), *fields]
            if (not signature.startswith(f"unsafe fn {name}<P0, P1>(")
                    or args(signature.partition("(")[2].partition(")")[0]) != public
                    or ") -> u32 where " not in signature):
                continue
            native = ", ".join(f"{key} : {ty}" for key, ty in fields)
            call = ", ".join(key for key, _ in fields)
            if code != (f'windows_core::link!("advapi32.dll" "system" fn {name}(servername : windows_core::PCWSTR, '
                        f'username : windows_core::PCWSTR, {native}) -> u32); '
                        f'unsafe {{ {name}(servername.param().abi(), username.param().abi(), {call}) }}'):
                continue
            pre = []
            for key, ty in fields:
                if ty == "u8":
                    pre.append(f"{key}@ <= 1")
                else:
                    # Use a complete set of supplied records in the second form.
                    prefix = "lmoldpresent@ != 0 ==> " if key == "lmoldowfpassword" else ""
                    pre.append(prefix + f"!{key}.is_null_logic() && {key}.is_aligned_logic()")
            return pre, []
    return [], []
