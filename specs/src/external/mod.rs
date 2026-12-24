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
