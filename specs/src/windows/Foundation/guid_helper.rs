//! Static Windows.Foundation methods depend on WinRT factory activation.
//! Their successful values are determined entirely by their inputs.
use creusot_std::prelude::*;
use windows::{
    Foundation::GuidHelper,
    core::{GUID, Result as WinResult},
};

extern_spec! {
    impl GuidHelper {
        #[ensures(match result { Ok(equal) => equal == (target == value), Err(_) => true })]
        fn Equals(target: GUID, value: GUID) -> WinResult<bool>;

        #[ensures(match result {
            Ok(id) => id.data1@ == 0 && id.data2@ == 0 && id.data3@ == 0
                && (forall<i: Int> 0 <= i && i < id.data4@.len() ==> id.data4@[i]@ == 0),
            Err(_) => true,
        })]
        fn Empty() -> WinResult<GUID>;
    }
}
