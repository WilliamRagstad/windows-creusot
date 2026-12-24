//! External specifications for the windows crate. The build host can also
//! expand the declarations without linking against any Windows libraries.
mod contracts;

#[cfg(windows)]
use creusot_std::prelude::*;
#[cfg(windows)]
#[allow(unused_imports)]
use windows::Win32::Globalization::MULTI_BYTE_TO_WIDE_CHAR_FLAGS;

#[cfg(windows)]
windows_contracts!(extern_spec);
