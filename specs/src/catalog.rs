// A group specifies its feature and Rust import scope. Each source contains one
// win32_spec! block under the corresponding namespace, regardless of testability.
// Order is stable so existing seeded campaigns retain their case order.
catalog! {
    network_management_iphelper("network-management-iphelper") {
        use creusot_std::prelude::*;
    } => [
        "windows/Win32/NetworkManagement/IpHelper/index.rs",
    ],

    foundation_status("foundation-status") {
        use creusot_std::prelude::*;
        use windows::core::NTSTATUS;
    } => [
        "windows/Win32/Foundation/status.rs",
    ],

    security("security") {
        use creusot_std::prelude::*;
    } => [
        "windows/Win32/Security/sid.rs",
    ],

    globalization("globalization") {
        use creusot_std::prelude::*;
    } => [
        "windows/Win32/Globalization/availability.rs",
        "windows/Win32/Globalization/locales.rs",
        "windows/Win32/Globalization/unicode.rs",
    ],

    system_threading("system-threading") {
        use creusot_std::prelude::*;
    } => [
        "windows/Win32/System/Threading/processors.rs",
    ],

    system_environment("system-environment") {
        use creusot_std::prelude::*;
    } => [
        "windows/Win32/System/Environment/directories.rs",
    ],

    system_information("system-information") {
        use creusot_std::prelude::*;
    } => [
        "windows/Win32/System/SystemInformation/directories.rs",
    ],

    storage_filesystem("storage-filesystem") {
        use creusot_std::prelude::*;
    } => [
        "windows/Win32/Storage/FileSystem/directories.rs",
    ],

    networking_winsock("networking-winsock") {
        use creusot_std::prelude::*;
    } => [
        "windows/Win32/Networking/WinSock/byte_order.rs",
    ],

    conversion("globalization") {
        use creusot_std::prelude::*;
        use windows::Win32::Globalization::MULTI_BYTE_TO_WIDE_CHAR_FLAGS;
    } => [
        "windows/Win32/Globalization/conversion.rs",
    ],

    system_windows_programming("system-windows-programming") {
        use creusot_std::prelude::*;
    } => [
        "windows/Win32/System/WindowsProgramming/arithmetic.rs",
    ],

    com("proof-com") {
        use creusot_std::prelude::*;
        use windows::Win32::Foundation::VARIANT_BOOL;
        use windows::Win32::System::Com::COINIT;
        use windows::core::{HRESULT, Result as WinResult};
    } => [
        "windows/Win32/System/Com/initialize.rs",
        "windows/Win32/System/Ole/automation.rs",
    ],

    network("proof-network") {
        use creusot_std::prelude::*;
        use windows::Win32::Networking::WinSock::{
            SEND_RECV_FLAGS, SOCKET, WINSOCK_SHUTDOWN_HOW, WINSOCK_SOCKET_TYPE, WSAEVENT,
            WSAPROTOCOL_INFOA, WSAPROTOCOL_INFOW,
        };
        use windows::core::Result as WinResult;
    } => [
        "windows/Win32/Networking/WinSock/winsock.rs",
    ],

    threading("proof-threading") {
        use creusot_std::{prelude::*, std::ptr::PointerExt};
        use windows::{
            Win32::{
                Foundation::{HANDLE, WAIT_EVENT},
                Security::SECURITY_ATTRIBUTES,
                System::Threading::*,
            },
            core::{PCWSTR, Param},
        };
    } => [
        "windows/Win32/System/Threading/process.rs",
        "windows/Win32/System/Threading/sync.rs",
        "windows/Win32/System/Threading/wait.rs",
    ],

    memory("proof-memory") {
        use creusot_std::{prelude::*, std::ptr::PointerExt};
        use windows::{
            Win32::{
                Foundation::{HANDLE, HGLOBAL, HLOCAL},
                System::Memory::*,
            },
            core::{PCSTR, PCWSTR, Param},
        };
    } => [
        "windows/Win32/System/Memory/heap.rs",
        "windows/Win32/System/Memory/pages.rs",
    ],

    storage("proof-storage") {
        use creusot_std::{prelude::*, std::ptr::PointerExt};
        use windows::{
            Win32::{
                Foundation::{FILETIME, HANDLE},
                Security::SECURITY_ATTRIBUTES,
                Storage::FileSystem::*,
            },
            core::{PCSTR, PCWSTR, Param},
        };
    } => [
        "windows/Win32/Storage/FileSystem/metadata.rs",
        "windows/Win32/Storage/FileSystem/open.rs",
        "windows/Win32/Storage/FileSystem/paths.rs",
    ],

    time("proof-time") {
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
    } => [
        "windows/Win32/System/SystemInformation/system.rs",
        "windows/Win32/System/Time/zones.rs",
        "windows/Win32/System/Performance/performance.rs",
        "windows/Win32/System/WindowsProgramming/auxiliary.rs",
        "windows/Win32/Media/multimedia.rs",
        "windows/Win32/Globalization/date_formats.rs",
        "windows/Win32/Globalization/calendar.rs",
        "windows/Win32/Globalization/icu.rs",
    ],

    geometry("proof-geometry") {
        use creusot_std::{prelude::*, std::ptr::PointerExt};
        use windows::Win32::{
            Foundation::{HWND, RECT},
            Graphics::Gdi::*,
        };
    } => [
        "windows/Win32/Graphics/Gdi/regions.rs",
        "windows/Win32/Graphics/Gdi/modes.rs",
        "windows/Win32/Graphics/Gdi/colors.rs",
    ],

    text("proof-text") {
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
    } => [
        "windows/Win32/Globalization/normalization.rs",
        "windows/Win32/Globalization/mapping.rs",
        "windows/Win32/Globalization/comparison.rs",
        "windows/Win32/Globalization/locale_info.rs",
        "windows/Win32/Globalization/number_formats.rs",
        "windows/Win32/Globalization/legacy.rs",
    ],

    foundation("proof-foundation") {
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
    } => [
        "windows/Win32/Foundation/release.rs",
        "windows/Win32/Security/sid_length.rs",
        "windows/Win32/System/SystemInformation/policy.rs",
        "windows/Win32/System/LibraryLoader/modules.rs",
        "windows/Win32/System/LibraryLoader/resources.rs",
        "windows/Win32/System/DataExchange/atoms.rs",
        "windows/Win32/System/WindowsProgramming/profiles.rs",
        "windows/Win32/System/ProcessStatus/process_names.rs",
    ],

    io("proof-io") {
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
    } => [
        "windows/Win32/System/IO/ports.rs",
        "windows/Win32/System/Pipes/pipes.rs",
        "windows/Win32/System/Mailslots/mailslots.rs",
        "windows/Win32/System/Console/console.rs",
        "windows/Win32/System/Memory/mapping.rs",
        "windows/Win32/System/Threading/synchronization.rs",
        "windows/Win32/System/Threading/multimedia.rs",
        "windows/Win32/Storage/FileSystem/files.rs",
        "windows/Win32/Storage/FileSystem/volumes.rs",
        "windows/Win32/Storage/FileSystem/path_names.rs",
    ],

    internet("proof-internet") {
        use creusot_std::{prelude::*, std::ptr::PointerExt};
        use windows::{
            Win32::{
                Foundation::{HANDLE, HWND, SYSTEMTIME, WAIT_EVENT, WIN32_ERROR},
                NetworkManagement::Ndis::NET_LUID_LH,
                Networking::WinSock::*,
            },
            core::{PCSTR, PCWSTR, PSTR, PWSTR, Param, Result as WinResult},
        };
    } => [
        "windows/Win32/Networking/WinSock/socket.rs",
        "windows/Win32/Networking/WinSock/transfer.rs",
        "windows/Win32/Networking/WinSock/events.rs",
        "windows/Win32/Networking/WinSock/lookup.rs",
        "windows/Win32/Networking/WinSock/presentation.rs",
        "windows/Win32/Networking/WinSock/parse.rs",
        "windows/Win32/Networking/WinSock/format.rs",
        "windows/Win32/NetworkManagement/IpHelper/interfaces.rs",
        "windows/Win32/Networking/WinHttp/winhttp.rs",
        "windows/Win32/Networking/WinInet/wininet.rs",
    ],
}
