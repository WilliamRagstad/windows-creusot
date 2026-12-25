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
        use windows::Win32::Foundation::{S_FALSE, S_OK, VARIANT_BOOL};
        use windows::Win32::System::Com::{
            COINIT, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, COINIT_SPEED_OVER_MEMORY,
        };
        use windows::core::{HRESULT, Result as WinResult};
    } => [
        "windows/Win32/System/Com/initialize.rs",
        "windows/Win32/System/Ole/automation.rs",
    ],

    network("proof-network") {
        use creusot_std::prelude::*;
        use windows::Win32::Networking::WinSock::{
            INVALID_SOCKET, MSG_OOB, MSG_PEEK, MSG_WAITALL, SD_BOTH, SD_RECEIVE, SEND_RECV_FLAGS,
            SOCKET, SOCKET_ERROR, SOL_SOCKET, SO_OPENTYPE,
            WINSOCK_SHUTDOWN_HOW, WINSOCK_SOCKET_TYPE, WSA_INVALID_EVENT, WSAEVENT,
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
                Foundation::{
                    HANDLE, WAIT_ABANDONED, WAIT_ABANDONED_0, WAIT_EVENT, WAIT_FAILED,
                    WAIT_IO_COMPLETION, WAIT_OBJECT_0, WAIT_TIMEOUT,
                },
                Security::SECURITY_ATTRIBUTES,
                System::{
                    SystemServices::MAXIMUM_WAIT_OBJECTS, Threading::*,
                    WindowsProgramming::THREAD_PRIORITY_ERROR_RETURN,
                },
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
                Foundation::{FILETIME, GENERIC_WRITE, HANDLE},
                Security::SECURITY_ATTRIBUTES,
                Storage::FileSystem::*,
                System::WindowsProgramming::DRIVE_RAMDISK,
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
                    CAL_RETURN_NUMBER, ENUM_DATE_FORMATS_FLAGS, TIME_FORMAT_FLAGS, U_MILLIS_PER_SECOND,
                    UCalendarDateFields,
                    UDateFormatField, UCAL_AM_PM, UCAL_DATE, UCAL_DAY_OF_WEEK, UCAL_DAY_OF_WEEK_IN_MONTH,
                    UCAL_DAY_OF_YEAR, UCAL_HOUR, UCAL_HOUR_OF_DAY, UCAL_MINUTE, UCAL_WEEK_OF_YEAR,
                    UDAT_AM_PM_FIELD, UDAT_DATE_FIELD, UDAT_DAY_OF_WEEK_FIELD, UDAT_DAY_OF_WEEK_IN_MONTH_FIELD,
                    UDAT_DAY_OF_YEAR_FIELD, UDAT_ERA_FIELD, UDAT_FRACTIONAL_SECOND_FIELD, UDAT_HOUR0_FIELD,
                    UDAT_HOUR1_FIELD, UDAT_HOUR_OF_DAY0_FIELD, UDAT_HOUR_OF_DAY1_FIELD, UDAT_MINUTE_FIELD,
                    UDAT_MONTH_FIELD, UDAT_WEEK_OF_MONTH_FIELD, UDAT_WEEK_OF_YEAR_FIELD,
                },
                Media::{TIMERR_NOCANDO, TIMERR_NOERROR},
                System::{
                    SystemServices::TIME_ZONE_ID_DAYLIGHT,
                    Time::{DYNAMIC_TIME_ZONE_INFORMATION, TIME_ZONE_ID_INVALID, TIME_ZONE_INFORMATION},
                },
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
                    SYSGEOTYPE, CP_UTF8, CSTR_EQUAL, CSTR_GREATER_THAN, FIND_ENDSWITH, FIND_FROMEND,
                    FIND_FROMSTART, FIND_STARTSWITH, GSS_ALLOW_INHERITED_COMMON, IDN_USE_STD3_ASCII_RULES,
                    LCMAP_LOWERCASE, LCMAP_UPPERCASE, LOCALE_RETURN_NUMBER, NormalizationC, NormalizationD,
                    NormalizationKC, NormalizationKD, WC_ERR_INVALID_CHARS,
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
                Security::{PSID, SECURITY_MAX_SID_SIZE},
                System::{
                    LibraryLoader::LOAD_LIBRARY_FLAGS,
                    SystemInformation::{DEP_SYSTEM_POLICY_TYPE, DEPPolicyAlwaysOff, DEPTotalPolicyCount},
                    WindowsProgramming::MAXINTATOM,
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
                Foundation::{GENERIC_WRITE, HANDLE},
                Security::SECURITY_ATTRIBUTES,
                Storage::FileSystem::{
                    CREATEFILE2_EXTENDED_PARAMETERS, FILE_CREATION_DISPOSITION,
                    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, CREATE_NEW, CREATE_ALWAYS,
                    OPEN_EXISTING, OPEN_ALWAYS, TRUNCATE_EXISTING, FindExInfoStandard, FindExInfoBasic,
                    FindExSearchLimitToDirectories, FindExSearchNameMatch, FindStreamInfoStandard,
                    FILE_FLAGS_AND_ATTRIBUTES, FILE_NOTIFY_CHANGE, FILE_SHARE_MODE,
                    FIND_FIRST_EX_FLAGS, FINDEX_INFO_LEVELS, FINDEX_SEARCH_OPS, STREAM_INFO_LEVELS,
                    TXFS_MINIVERSION, WIN32_FIND_DATAA,
                },
                System::{
                    Console::STD_HANDLE,
                    Memory::{MEM_EXTENDED_PARAMETER, PAGE_PROTECTION_FLAGS},
                    Pipes::{NAMED_PIPE_MODE, PIPE_UNLIMITED_INSTANCES},
                    Threading::{
                        CREATE_EVENT, CREATE_EVENT_INITIAL_SET, CREATE_EVENT_MANUAL_RESET,
                        CREATE_MUTEX_INITIAL_OWNER, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                        CREATE_WAITABLE_TIMER_MANUAL_RESET, SYNCHRONIZATION_ACCESS_RIGHTS,
                    },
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
                Foundation::{
                    ERROR_INVALID_PARAMETER, HANDLE, HWND, NO_ERROR, STATUS_INVALID_PARAMETER,
                    STATUS_SUCCESS, SYSTEMTIME, WAIT_EVENT, WIN32_ERROR,
                },
                NetworkManagement::Ndis::NET_LUID_LH,
                Networking::{
                    WinHttp::WINHTTP_TIME_FORMAT_BUFSIZE,
                    WinInet::{INTERNET_RFC1123_BUFSIZE, INTERNET_RFC1123_FORMAT},
                    WinSock::*,
                },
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

    wdk_bits("wdk-bit-scan") {
        use creusot_std::prelude::*;
    } => [
        "windows/Wdk/System/SystemServices/bit_scan.rs",
    ],
}
