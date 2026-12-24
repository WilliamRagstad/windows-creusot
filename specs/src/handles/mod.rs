//! Sentinel tests in the Rust bindings. A non-sentinel value carries no permission,
//! lifetime or guarantee that a Windows object still exists.
#[allow(unused_imports)]
use creusot_std::{prelude::*, std::ptr::PointerExt};

include!("catalog.rs");
