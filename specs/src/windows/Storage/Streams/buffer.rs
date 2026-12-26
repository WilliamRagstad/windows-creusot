//! Observe only the immutable capacity across calls. Length and contents
//! require the revisioned alias model in models::streams.
use crate::winrt_error::failed;
use creusot_std::prelude::*;
use windows::{Storage::Streams::Buffer, core::Result as WinResult};

#[logic(opaque)]
pub fn capacity(_buffer: Buffer) -> u32 {
    dead
}

extern_spec! {
    impl Buffer {
        #[ensures(match result { Ok(b) => capacity(b) == requested, Err(e) => failed(e) })]
        fn Create(requested: u32) -> WinResult<Self>;

        #[ensures(match result { Ok(n) => n == capacity(*self), Err(e) => failed(e) })]
        fn Capacity(&self) -> WinResult<u32>;

        #[ensures(match result { Ok(n) => n@ <= capacity(*self)@, Err(e) => failed(e) })]
        fn Length(&self) -> WinResult<u32>;

        #[ensures(match result { Ok(()) => value@ <= capacity(*self)@, Err(e) => failed(e) })]
        fn SetLength(&self, value: u32) -> WinResult<()>;
    }
}
