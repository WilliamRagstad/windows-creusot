# ICU properties, UTF-16 operations and conversions

`proof-win32-icu` selects `globalization` and adds 93 Win32 bindings. The
[existing scalar contracts](../specs/src/windows/Win32/Globalization/unicode.rs)
cover digit conversion, character classes, simple case mapping and mirroring.

| Source | Calls | Examples |
| --- | ---: | --- |
| [Properties and iterators](../specs/src/windows/Win32/Globalization/icu_properties.rs) | 41 | Collation fields, property selectors, script metadata, ordered UnicodeSet indices, trie ranges and break boundaries |
| [UTF-16 operations](../specs/src/windows/Win32/Globalization/icu_strings.rs) | 36 | Length, code point counts, copies, comparisons and searches |
| [Conversions](../specs/src/windows/Win32/Globalization/icu_convert.rs) | 16 | Destination identity, scalar replacement characters, preflight capacities, case mapping and escape decoding |

## Stable domains

- The three [collation extractors](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/icu.h#L32781-L32808)
  split a signed 32-bit element into unsigned fields of 16, 8 and 8 bits.
  Adding 2³² before division and remainder preserves all three fields,
  including the high bit for negative orders. The [ICU implementation](https://github.com/unicode-org/icu/blob/release-76-1/icu4c/source/i18n/ucoleitr.cpp#L514-L529)
  independently uses shifts and masks.
- [Integer property queries](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/icu.h#L18360-L18449)
  select binary properties 0 through 43 and five enumerated properties.
  The contracts give the general category and bidi direction for every
  ASCII input. They also characterize ASCII hexadecimal digits,
  noncharacters and Unicode White_Space over the full code point domain.
  `UBool` predicates use zero versus nonzero. The integer property API
  guarantees a binary value of zero or one.
- [Script metadata](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/icu.h#L7603-L7648)
  is restricted to ten scripts with stable classifications. The three
  [range functions](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/icu.h#L11807-L11828)
  exclude filters. A valid start gives an inclusive endpoint and an invalid
  start gives −1. Fixed surrogate options extend the range through the
  remaining lead or full surrogate block when the start lies in that block.

## Raw pointer boundaries

[ICU distinguishes](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/icu.h#L25983-L26030)
explicit lengths from −1 for NUL termination. For a counted input of
`n` UTF-16 units, the code point count `k` satisfies `k ≤ n ≤ 2k`.
These bounds determine the threshold test whenever the threshold is
below the minimum or at least the maximum possible count. They also cover
embedded NULs and unpaired surrogates.

[Search results](https://unicode-org.github.io/icu-docs/apidoc/released/icu4c/ustring_8h.html)
use byte addresses and two-byte code units. A supplementary code point
requires room for four bytes. Substring lengths bound the entire match
when both lengths are explicit. Both substring directions return the
original pointer for an empty pattern. The copy and move calls return
the destination. Positive-length `u_memcpy` requires disjoint regions,
while `u_memmove` allows overlap.

Conversions accept preflight buffers subject to API-specific capacity
rules. In particular, [lenient UTF-8 conversion](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/icu.h#L27307-L27347)
requires room for at least the source byte count when known. A replacement
is either −1 for strict error handling or a Unicode scalar. A conversion
can return null, and pointer identity alone does not establish successful
completion. The caller must independently verify `UErrorCode`, allocation
sizes, writable storage, valid object lifetimes, disjointness where
required and termination of uncounted strings. Raw pointers do not expose
the written bytes in these postconditions.

## Checks

Run from the repository root with the documented toolchain.

```sh
python3 scripts/test_win32_icu.py
python3 scripts/check-external.py --group proof-win32-icu
```

[Portable tests](../scripts/test_win32_icu.py) check captured clauses.
On Linux with versioned system ICU libraries, four additional tests call
the host ICU functions through `ctypes`. They compare the three collation
fields for 196,799 signed inputs, exercise 1,365 short UTF-16 vectors in
both length modes, check destination identity for seven operations, and
test ASCII closure lengths. These checks complement the downstream
Creusot import audit. Windows runtime conformance still depends on the
target's ICU version and available exports.
