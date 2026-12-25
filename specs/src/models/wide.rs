//! Output lengths on successful writes, in UTF-16 code units.
use creusot_std::prelude::*;

/// For APIs whose successful count includes the first NUL.
#[logic(open, prophetic)]
pub fn terminated(dst: &mut [u16], count: Int) -> bool {
    pearlite! {
        (^dst)@.len() == (*dst)@.len() && 0 < count && count <= (*dst)@.len()
        && (^dst)@[count - 1]@ == 0
        && (forall<i: Int> 0 <= i && i < count - 1 ==> (^dst)@[i]@ != 0)
    }
}

#[logic(open, prophetic)]
pub fn terminated_output(dst: Option<&mut [u16]>, count: Int) -> bool {
    pearlite! {
        match dst { None => false, Some(b) => terminated(b, count) }
    }
}

/// For lengths excluding the terminator. The addition is on mathematical integers.
#[logic(open, prophetic)]
pub fn path_written(dst: Option<&mut [u16]>, length: Int) -> bool {
    pearlite! { length > 0 && terminated_output(dst, length + 1) }
}

/// The returned temporary directory includes a final backslash (U+005C).
#[logic(open, prophetic)]
pub fn temp_path_written(dst: Option<&mut [u16]>, length: Int) -> bool {
    pearlite! {
        path_written(dst, length) && match dst {
            Some(b) => (^b)@[length - 1]@ == 0x005c,
            None => false,
        }
    }
}
