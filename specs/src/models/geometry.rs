//! Relations between snapshots of Win32 coordinates in the same logical space.
//! Compute in mathematical integers, then check whether the result fits a LONG.
use super::value::{contains_point, rect_height, rect_nonempty, rect_width, same_extent};
use creusot_std::prelude::*;
use windows::Win32::Foundation::{POINT, RECT, SIZE};

#[logic(open)]
pub fn fits_long(n: Int) -> bool {
    pearlite! { -2147483648 <= n && n <= 2147483647 }
}

/// A RECT can have valid edges while its signed width overflows a SIZE field.
#[logic(open)]
pub fn extent_fits(r: RECT) -> bool {
    pearlite! { fits_long(rect_width(r)) && fits_long(rect_height(r)) }
}

#[logic(open)]
pub fn ordered_edges(r: RECT) -> bool {
    pearlite! { r.left@ <= r.right@ && r.top@ <= r.bottom@ }
}

/// The canonical empty rectangle written by SetRectEmpty.
#[logic(open)]
pub fn zero_rect(r: RECT) -> bool {
    pearlite! { r.left@ == 0 && r.top@ == 0 && r.right@ == 0 && r.bottom@ == 0 }
}

#[logic(open)]
pub fn equal_rects(a: RECT, b: RECT) -> bool {
    pearlite! {
        a.left == b.left && a.top == b.top && a.right == b.right && a.bottom == b.bottom
    }
}

/// A nonnegative count of integer grid points. Inverted rectangles are empty.
#[logic(open)]
pub fn rect_area(r: RECT) -> Int {
    pearlite! { if rect_nonempty(r) { rect_width(r) * rect_height(r) } else { 0 } }
}

#[logic(open)]
pub fn rect_from_origin_size(r: RECT, origin: POINT, size: SIZE) -> bool {
    pearlite! { r.left == origin.x && r.top == origin.y && same_extent(r, size) }
}

/// Set containment. Every empty rectangle is a subset of every other rectangle.
#[logic(open)]
pub fn rect_subset(inner: RECT, outer: RECT) -> bool {
    pearlite! {
        !rect_nonempty(inner) || (
            outer.left@ <= inner.left@ && inner.right@ <= outer.right@ &&
            outer.top@ <= inner.top@ && inner.bottom@ <= outer.bottom@
        )
    }
}

/// Strict inequalities exclude rectangles that touch only at an edge or a corner.
#[logic(open)]
pub fn overlaps(a: RECT, b: RECT) -> bool {
    pearlite! {
        rect_nonempty(a) && rect_nonempty(b) &&
        a.left@ < b.right@ && b.left@ < a.right@ &&
        a.top@ < b.bottom@ && b.top@ < a.bottom@
    }
}

/// Clipping to a common rectangle, with canonical empty output on a miss.
#[logic(open)]
pub fn intersection(a: RECT, b: RECT, out: RECT) -> bool {
    pearlite! {
        if overlaps(a, b) {
            out.left@ == (if a.left@ > b.left@ { a.left@ } else { b.left@ }) &&
            out.top@ == (if a.top@ > b.top@ { a.top@ } else { b.top@ }) &&
            out.right@ == (if a.right@ < b.right@ { a.right@ } else { b.right@ }) &&
            out.bottom@ == (if a.bottom@ < b.bottom@ { a.bottom@ } else { b.bottom@ })
        } else {
            zero_rect(out)
        }
    }
}

/// Smallest axis-aligned bounding rectangle. Gaps between disjoint inputs are filled.
#[logic(open)]
pub fn bounding_union(a: RECT, b: RECT, out: RECT) -> bool {
    pearlite! {
        if !rect_nonempty(a) {
            if rect_nonempty(b) { equal_rects(out, b) } else { zero_rect(out) }
        } else if !rect_nonempty(b) {
            equal_rects(out, a)
        } else {
            out.left@ == (if a.left@ < b.left@ { a.left@ } else { b.left@ }) &&
            out.top@ == (if a.top@ < b.top@ { a.top@ } else { b.top@ }) &&
            out.right@ == (if a.right@ > b.right@ { a.right@ } else { b.right@ }) &&
            out.bottom@ == (if a.bottom@ > b.bottom@ { a.bottom@ } else { b.bottom@ })
        }
    }
}

#[logic(open)]
pub fn point_offset(p: POINT, dx: Int, dy: Int, out: POINT) -> bool {
    pearlite! { out.x@ == p.x@ + dx && out.y@ == p.y@ + dy }
}

#[logic(open)]
pub fn offset_fits(r: RECT, dx: Int, dy: Int) -> bool {
    pearlite! {
        fits_long(r.left@ + dx) && fits_long(r.right@ + dx) &&
        fits_long(r.top@ + dy) && fits_long(r.bottom@ + dy)
    }
}

#[logic(open)]
pub fn rect_offset(r: RECT, dx: Int, dy: Int, out: RECT) -> bool {
    pearlite! {
        out.left@ == r.left@ + dx && out.right@ == r.right@ + dx &&
        out.top@ == r.top@ + dy && out.bottom@ == r.bottom@ + dy
    }
}

#[logic(open)]
pub fn inflation_fits(r: RECT, dx: Int, dy: Int) -> bool {
    pearlite! {
        fits_long(r.left@ - dx) && fits_long(r.right@ + dx) &&
        fits_long(r.top@ - dy) && fits_long(r.bottom@ + dy)
    }
}

/// Negative deltas shrink the rectangle and can invert it.
#[logic(open)]
pub fn rect_inflated(r: RECT, dx: Int, dy: Int, out: RECT) -> bool {
    pearlite! {
        out.left@ == r.left@ - dx && out.right@ == r.right@ + dx &&
        out.top@ == r.top@ - dy && out.bottom@ == r.bottom@ + dy
    }
}

#[logic]
#[requires(rect_from_origin_size(r, origin, size))]
#[ensures(rect_nonempty(r) == (size.cx@ > 0 && size.cy@ > 0))]
pub fn size_controls_emptiness(r: RECT, origin: POINT, size: SIZE) {}

#[logic]
#[requires(rect_subset(a, b) && contains_point(a, p))]
#[ensures(contains_point(b, p))]
pub fn subset_preserves_points(a: RECT, b: RECT, p: POINT) {}

#[logic]
#[requires(a.right == b.left || a.bottom == b.top)]
#[ensures(!overlaps(a, b))]
pub fn touching_is_disjoint(a: RECT, b: RECT) {}

#[logic]
#[requires(intersection(a, b, out))]
#[ensures(rect_nonempty(out) == overlaps(a, b))]
pub fn clipping_succeeds_iff_overlap(a: RECT, b: RECT, out: RECT) {}

#[logic]
#[requires(intersection(a, b, out))]
#[ensures(contains_point(out, p) == (contains_point(a, p) && contains_point(b, p)))]
pub fn clipping_preserves_common_points(a: RECT, b: RECT, out: RECT, p: POINT) {}

#[logic]
#[requires(bounding_union(a, b, out))]
#[ensures(rect_subset(a, out) && rect_subset(b, out))]
pub fn union_covers_inputs(a: RECT, b: RECT, out: RECT) {}

#[logic]
#[requires(rect_offset(r, dx, dy, out))]
#[ensures(rect_width(r) == rect_width(out) && rect_height(r) == rect_height(out))]
pub fn offset_preserves_extent(r: RECT, dx: Int, dy: Int, out: RECT) {}

#[logic]
#[requires(rect_offset(r, dx, dy, out) && point_offset(p, dx, dy, q))]
#[ensures(contains_point(r, p) == contains_point(out, q))]
pub fn offset_preserves_membership(r: RECT, p: POINT, dx: Int, dy: Int, out: RECT, q: POINT) {}

#[logic]
#[requires(rect_inflated(r, dx, dy, out))]
#[ensures(rect_width(out) == rect_width(r) + 2 * dx && rect_height(out) == rect_height(r) + 2 * dy)]
pub fn inflation_extent(r: RECT, dx: Int, dy: Int, out: RECT) {}

#[logic]
#[requires(rect_inflated(r, dx, dy, out) && 0 <= dx && 0 <= dy)]
#[ensures(rect_subset(r, out))]
pub fn inflation_covers_input(r: RECT, dx: Int, dy: Int, out: RECT) {}
