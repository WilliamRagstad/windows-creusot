# Value models for Windows

Enable `value-models` on your `windows-creusot` dependency. The
[model module](../specs/src/models/value.rs) is visible when Creusot checks a
Windows target. Application code keeps its original `windows` types and calls.
The models are erased from ordinary builds.

## Use a predicate

```rust
use creusot_std::prelude::*;
use windows::core::HRESULT;
#[cfg(creusot)]
use windows_creusot::models::value::succeeded;

#[ensures(result == succeeded(hr))]
pub fn operation_succeeded(hr: HRESULT) -> bool {
    hr.is_ok()
}
```

Creusot sees the postcondition of the original `HRESULT::is_ok` call through
the imported crate. `succeeded(hr)` is true even for the nonzero success value
`S_FALSE`. If you only need the method contracts, import the crate with
`#[cfg(creusot)] use windows_creusot as _;`.

## Models and their limits

T1 functions expose fields as mathematical values. For example,
`filetime_ticks(t)` combines the two unsigned words using unbounded integer
arithmetic. T2 functions express relations you can state in a precondition or
postcondition. A `RECT` with reversed edges is representable, so
`rect_nonempty(r)` is an explicit predicate. No global invariant is assumed.

| Family | Types | What you can express |
| --- | --- | --- |
| Status | `BOOL`, `VARIANT_BOOL`, `HRESULT`, `NTSTATUS`, `WIN32_ERROR` | Nonzero truth, canonical automation booleans, signed success, HRESULT low word, NT severity and zero Win32 error |
| Identity | `GUID`, `DEVPROPKEY`, `PROPERTYKEY`, `LUID` | Field equality and raw identifier bits. Matching key fields does not equate property domains |
| Scalar storage | `COLORREF`, `WPARAM`, `LPARAM`, `LRESULT` | Direct RGB channels and platform-width message words. These projections do not interpret pointer payloads |
| Geometry | `RECT`, `RECTL`, `POINT`, `POINTL`, `POINTS`, `SIZE`, `GOFFSET` | Signed extents, half-open containment, edge agreement, coordinate conversions and glyph displacement |
| Time | `FILETIME`, `SYSTEMTIME`, `TIME_ZONE_INFORMATION`, `DYNAMIC_TIME_ZONE_INFORMATION` | Raw ticks, Gregorian dates, civil clock, milliseconds of day and bias fields |
| Globalization | `MULTI_BYTE_TO_WIDE_CHAR_FLAGS`, `COMPARESTRING_RESULT`, `CPINFO`, `CPINFOEXA`, `CPINFOEXW` | UTF-8 conversion flags, three-way comparison sign and code-page metadata |
| System information | `MEMORYSTATUS`, `MEMORYSTATUSEX`, `OSVERSIONINFOW`, `OSVERSIONINFOEXW`, `CACHE_DESCRIPTOR`, `SYSTEM_PROCESSOR_CYCLE_TIME_INFORMATION` | Snapshot arithmetic, reported version agreement, line-size divisibility and cycle counts |

The following distinctions matter when reusing the models.

- `BOOL` can carry API-specific sentinels. An API's own failure rule takes precedence over a simple truth test.
- `filetime_ticks` preserves sentinel bit patterns. Interpret it as an absolute timestamp only where the API specifies that meaning.
- `calendar_date` ignores weekday, and `ordinary_clock` excludes leap seconds. The year-zero recurring transition encoding has separate semantics. `bias_minutes` requires the caller to choose which rule applies.
- `nominal_encoded_bytes` is a product of the nominal character count and reported width. It does not establish a buffer bound for a particular conversion.
- `physical_snapshot_ordered` relates fields in one snapshot. It places no requirement on later calls.

## Verification scope

The module supplies 47 open logic definitions over 35 Windows types and four
lemma obligations. The lemmas concern rectangle containment, unsigned tick
bounds, civil clock bounds and physical memory arithmetic. The [proof job](../.github/workflows/proofs.yml)
runs Why3find on these goals without `trusted` annotations. The separate
translation checks only the contracts loaded by callers.

Seven external method contracts connect the models to Microsoft's
[windows-result sources](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/result/src).
They cover `BOOL::as_bool`, and `is_ok` and `is_err` on each of `HRESULT`,
`NTSTATUS` and `WIN32_ERROR`. These method contracts are assumptions for
downstream verification. Their bodies are outside the generated native
property suite. Review the upstream methods when updating the pinned bindings.

Microsoft documents the relevant [rectangle boundaries](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-ptinrect),
[FILETIME representation](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ns-minwinbase-filetime),
[SYSTEMTIME fields](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ns-minwinbase-systemtime),
[time-zone bias](https://learn.microsoft.com/en-us/windows/win32/api/timezoneapi/ns-timezoneapi-time_zone_information)
and [code-page information](https://learn.microsoft.com/en-us/windows/win32/api/winnls/ns-winnls-cpinfo).
