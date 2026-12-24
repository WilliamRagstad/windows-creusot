//! Additional external contracts. These APIs require state, pointers or result projections
//! that are intentionally outside the executable property runner.

#[cfg(feature = "proof-com")]
mod com {
    use creusot_std::prelude::*;
    use windows::Win32::Foundation::VARIANT_BOOL;
    use windows::Win32::System::Com::COINIT;
    use windows::core::{HRESULT, Result as WinResult};
    include!("com/initialize.rs"); // 2
    include!("com/automation.rs"); // 34 (26 exact scalar conversions and 8 canonical VARIANT_BOOL)
}

#[cfg(feature = "proof-network")]
mod network {
    use creusot_std::prelude::*;
    use windows::Win32::Networking::WinSock::{
        SEND_RECV_FLAGS, SOCKET, WINSOCK_SHUTDOWN_HOW, WINSOCK_SOCKET_TYPE, WSAEVENT,
        WSAPROTOCOL_INFOA, WSAPROTOCOL_INFOW,
    };
    use windows::core::Result as WinResult;
    include!("network/winsock.rs"); // 14
}

#[cfg(feature = "proof-threading")]
mod threading {
    use creusot_std::{prelude::*, std::ptr::PointerExt};
    use windows::{
        Win32::{
            Foundation::{HANDLE, WAIT_EVENT},
            Security::SECURITY_ATTRIBUTES,
            System::Threading::*,
        },
        core::{PCWSTR, Param},
    };
    include!("threading/process.rs");
    include!("threading/sync.rs");
    include!("threading/wait.rs");
}
#[cfg(feature = "proof-memory")]
mod memory {
    use creusot_std::{prelude::*, std::ptr::PointerExt};
    use windows::{
        Win32::{
            Foundation::{HANDLE, HGLOBAL, HLOCAL},
            System::Memory::*,
        },
        core::{PCSTR, PCWSTR, Param},
    };
    include!("memory/heap.rs");
    include!("memory/pages.rs");
}
#[cfg(feature = "proof-storage")]
mod storage {
    use creusot_std::{prelude::*, std::ptr::PointerExt};
    use windows::{
        Win32::{
            Foundation::{FILETIME, HANDLE},
            Security::SECURITY_ATTRIBUTES,
            Storage::FileSystem::*,
        },
        core::{PCSTR, PCWSTR, Param},
    };
    include!("storage/metadata.rs");
    include!("storage/open.rs");
    include!("storage/paths.rs");
}

#[cfg(feature = "proof-time")]
mod time {
    use creusot_std::{prelude::*, std::ptr::PointerExt};
    use windows::{
        Win32::{
            Foundation::{FILETIME, SYSTEMTIME},
            Globalization::{
                ENUM_DATE_FORMATS_FLAGS, TIME_FORMAT_FLAGS, UCalendarDateFields, UDateFormatField,
            },
            System::Time::{DYNAMIC_TIME_ZONE_INFORMATION, TIME_ZONE_INFORMATION},
        },
        core::{PCSTR, PCWSTR, Param, Result as WinResult},
    };
    include!("time/system.rs");
    include!("time/zones.rs");
    include!("time/performance.rs");
    include!("time/auxiliary.rs");
    include!("time/multimedia.rs");
    include!("time/formats.rs");
    include!("time/calendar.rs");
    include!("time/icu.rs");
}

#[cfg(feature = "proof-geometry")]
mod geometry {
    use creusot_std::{prelude::*, std::ptr::PointerExt};
    use windows::Win32::{
        Foundation::{HWND, RECT},
        Graphics::Gdi::*,
    };
    include!("geometry/regions.rs");
    include!("geometry/modes.rs");
    include!("geometry/colors.rs");
}

#[cfg(feature = "proof-text")]
mod text {
    use creusot_std::{prelude::*, std::ptr::PointerExt};
    use windows::{
        Win32::{
            Foundation::LPARAM,
            Globalization::{
                COMPARE_STRING_FLAGS, COMPARESTRING_RESULT, CURRENCYFMTA, CURRENCYFMTW,
                FOLD_STRING_MAP_FLAGS, NLSVERSIONINFO, NORM_FORM, NUMBERFMTA, NUMBERFMTW,
                SYSGEOTYPE,
            },
        },
        core::{BOOL, PCSTR, PCWSTR, PSTR, PWSTR, Param},
    };
    include!("text/conversion.rs");
    include!("text/mapping.rs");
    include!("text/comparison.rs");
    include!("text/locale.rs");
    include!("text/format.rs");
    include!("text/legacy.rs");
}

#[cfg(feature = "proof-foundation")]
mod foundation {
    use creusot_std::{prelude::*, std::ptr::PointerExt};
    use windows::{
        Win32::{
            Foundation::{HANDLE, HGLOBAL, HLOCAL, HMODULE, HRSRC},
            Security::PSID,
            System::{
                LibraryLoader::LOAD_LIBRARY_FLAGS, SystemInformation::DEP_SYSTEM_POLICY_TYPE,
            },
        },
        core::{BOOL, PCSTR, PCWSTR, Param, Result as WinResult},
    };
    include!("foundation/release.rs");
    include!("foundation/sid.rs");
    include!("foundation/policy.rs");
    include!("foundation/modules.rs");
    include!("foundation/resources.rs");
    include!("foundation/atoms.rs");
    include!("foundation/profiles.rs");
    include!("foundation/process_names.rs");
}

#[cfg(feature = "proof-io")]
mod io {
    use creusot_std::{prelude::*, std::ptr::PointerExt};
    use windows::{
        Win32::{
            Foundation::HANDLE,
            Security::SECURITY_ATTRIBUTES,
            Storage::FileSystem::{
                CREATEFILE2_EXTENDED_PARAMETERS, FILE_CREATION_DISPOSITION,
                FILE_FLAGS_AND_ATTRIBUTES, FILE_NOTIFY_CHANGE, FILE_SHARE_MODE,
                FIND_FIRST_EX_FLAGS, FINDEX_INFO_LEVELS, FINDEX_SEARCH_OPS, STREAM_INFO_LEVELS,
                TXFS_MINIVERSION, WIN32_FIND_DATAA,
            },
            System::{
                Console::STD_HANDLE,
                Memory::{MEM_EXTENDED_PARAMETER, PAGE_PROTECTION_FLAGS},
                Pipes::NAMED_PIPE_MODE,
                Threading::{CREATE_EVENT, SYNCHRONIZATION_ACCESS_RIGHTS},
            },
        },
        core::{PCSTR, PCWSTR, PSTR, PWSTR, Param, Result as WinResult},
    };
    include!("io/ports.rs");
    include!("io/pipes.rs");
    include!("io/mailslots.rs");
    include!("io/console.rs");
    include!("io/mapping.rs");
    include!("io/synchronization.rs");
    include!("io/multimedia.rs");
    include!("io/files.rs");
    include!("io/volumes.rs");
    include!("io/paths.rs");
}

#[cfg(feature = "proof-internet")]
mod internet {
    use creusot_std::{prelude::*, std::ptr::PointerExt};
    use windows::{
        Win32::{
            Foundation::{HANDLE, HWND, SYSTEMTIME, WAIT_EVENT, WIN32_ERROR},
            NetworkManagement::Ndis::NET_LUID_LH,
            Networking::WinSock::*,
        },
        core::{PCSTR, PCWSTR, PSTR, PWSTR, Param, Result as WinResult},
    };
    include!("internet/socket.rs");
    include!("internet/transfer.rs");
    include!("internet/events.rs");
    include!("internet/lookup.rs");
    include!("internet/presentation.rs");
    include!("internet/parse.rs");
    include!("internet/format.rs");
    include!("internet/interfaces.rs");
    include!("internet/winhttp.rs");
    include!("internet/wininet.rs");
}
