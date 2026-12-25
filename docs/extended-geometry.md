# Rectangles and GDI

Enable `value-models` for coordinate arithmetic and `proof-geometry` for GDI
external specifications. The features are independent. Both operate on the
[original Rust bindings](https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/Graphics/Gdi/mod.rs).
All operations described here are verification-only.

## Rectangle relations

The [geometry module](../specs/src/models/geometry.rs) adds 16 logical
definitions and 10 lemma goals. It reuses [the value model](value-models.md)
for `RECT`, `POINT` and `SIZE`. Coordinates must share a logical space and unit.
Width and height are signed differences. Two representable edges can differ
by more than a signed 32-bit integer, so `extent_fits` checks a separate
condition before converting to `SIZE`.

| Operation | Semantics and proof goals |
| --- | --- |
| [Point membership](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-ptinrect) | Left and top are inclusive. Right and bottom are exclusive. A subset preserves point membership. |
| [Emptiness](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-isrectempty) | Nonpositive extent on either axis gives an empty set. A rectangle built from a point and a size is nonempty exactly when both size fields are positive. |
| [Intersection](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-intersectrect) | Clipping preserves exactly the common points. Overlap is equivalent to a nonempty output. Sharing only an edge gives no overlap. The model chooses all zeroes for an empty result. |
| [Bounding union](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-unionrect) | Ignore empty inputs and include both point sets. A gap between disjoint inputs also belongs to the enclosing rectangle. |
| [Offset](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-offsetrect) | Translation preserves extent. Moving both a point and a rectangle by the same vector preserves membership. |
| [Inflation](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-inflaterect) | Each dimension changes by twice its delta. Nonnegative deltas preserve containment. Negative deltas can invert a rectangle. |

All computations use mathematical integers. `offset_fits` and
`inflation_fits` check all four destination coordinates. For example, a
rectangle whose right edge equals `i32::MAX` has no representable translation
one unit to the right. The relations make no claim about native overflow,
pointer access, DPI conversion or device mapping. They do not attach
postconditions to raw-pointer functions such as `IntersectRect`. Callers need
an independent argument connecting the snapshots to the actual storage.

## GDI external specifications

The 34 proof-only functions have 18 preconditions and 34 postconditions.
The clauses assume valid native calls. The caller retains responsibility for
live handles, writable storage, object selection, cleanup and synchronization.

| Source | Functions | Assumptions checked at call sites |
| --- | ---: | --- |
| [Region and clipping APIs](../specs/src/windows/Win32/Graphics/Gdi/regions.rs) | 16 | Four-way complexity results, three-way retrieval results, combination modes, SYSRGN and non-null output pointers |
| [Drawing modes](../specs/src/windows/Win32/Graphics/Gdi/modes.rs) | 14 | Arc direction, background, graphics, polygon fill, mapping, raster operation and stretch mode ranges, including zero on failure |
| [Color tables and palettes](../specs/src/windows/Win32/Graphics/Gdi/colors.rs) | 4 | Nonempty slices and bounded DWORD lengths. Returned counts cannot exceed capacities. |

[CombineRgn](https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-combinergn)
allows the destination to alias a source. The second source can be absent
for `RGN_COPY`. [ExtSelectClipRgn](https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-extselectcliprgn)
also treats copy mode specially. Error, empty, simple and complex classify
a region with codes 0 through 3. In contrast,
[GetClipRgn](https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-getcliprgn)
and [GetRandomRgn](https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-getrandomrgn)
use −1 for failure, 0 for absent and 1 for present.

A successful setter such as [SetMapMode](https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-setmapmode)
or [SetROP2](https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-setrop2)
returns the previous mode. Its numeric range cannot establish a relationship
between two successive calls. The transfer contracts cover bounded
[palette](https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-getpaletteentries)
and [DIB](https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-getdibcolortable)
buffers. Null queries and exact color contents remain open.
