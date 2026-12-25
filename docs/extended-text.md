# Win32 text and locale contracts

Enable `proof-text` for 33 more functions in `windows::Win32::Globalization`.
The [pinned Rust projection][rust] supplies the parameter types, optional
outputs and checked slice-length conversions. These declarations add 76
preconditions and 74 postconditions. A separate Creusot 0.16 consumer
instantiated the generic string parameters with `PCSTR` and `PCWSTR`.
All 33 calls imported their clauses in Coma. These functions have no
native property campaign.

| Source | Functions | Key guarantees |
| --- | ---: | --- |
| [Conversion](../specs/src/windows/Win32/Globalization/normalization.rs) | 7 | Strict UTF-8 output bounds, ASCII preservation, IDN ASCII output, normalization and folding counts |
| [Comparison](../specs/src/windows/Win32/Globalization/comparison.rs) | 7 | Comparison result codes, ordinal matches, search indices and failure sentinels |
| [Mapping](../specs/src/windows/Win32/Globalization/mapping.rs) | 3 | Uppercase and lowercase output bounds for ANSI, Unicode and named locales |
| [Locale](../specs/src/windows/Win32/Globalization/locale_info.rs) | 8 | Numeric sizes, script-list delimiters, geographical data bounds and locale name termination |
| [Formatting](../specs/src/windows/Win32/Globalization/number_formats.rs) | 6 | Number and currency formatting using the locale defaults |
| [Bounded copying](../specs/src/windows/Win32/Globalization/legacy.rs) | 2 | Existence of a terminator after successful legacy copies |

## Using the postconditions

- **Conversion.** [WideCharToMultiByte][wide] uses `CP_UTF8` and
  `WC_ERR_INVALID_CHARS`. For a successful conversion of `n` UTF-16
  code units the byte count lies between `n` and `3n`. A surrogate
  pair consumes two units and produces four bytes. Explicitly counted ASCII
  input, including embedded zeros, has an identical output prefix on a
  successful write. [NormalizeString][norm] can return a negative value on
  failure. A sizing reply may be an estimate. Only a successful write
  carries the ASCII identity guarantee. The [IDN][idn] contracts allow
  flags zero or `IDN_USE_STD3_ASCII_RULES`. [FoldString][fold] can return a
  maximum length during a query.
- **Comparison.** [CompareStringEx][cmp] returns zero on failure and
  `CSTR_LESS_THAN`, `CSTR_EQUAL` or `CSTR_GREATER_THAN` on success.
  Linguistic equality allows
  different sequences. Successful [case-sensitive ordinal equality][ord]
  implies identical UTF-16 units. [FindStringOrdinal][find] gives a
  same-length match, so its ending offset is bounded. A successful
  [linguistic search][nls] may match a different number of units. Both
  searches use −1 for failure. Index zero is a possible match.
- **Sizes.** An output length of zero permits sizing where documented.
  In [LCMapStringEx][map] the selected flags exclude binary sort keys
  and hashes. [GetLocaleInfoA][localea] can report a numeric DWORD in
  four bytes and [GetLocaleInfoEx][localeex] in two wide units.
  [GetGeoInfoEx][geo] documents a byte count, while the binding supplies
  a slice length in wide units. Its conservative bound is twice the slice
  length. [GetStringScripts][scripts] reports four-letter codes separated
  and terminated by semicolons followed by a single NUL. The successful
  count for a written list is therefore `5k + 1`.
- **Termination.** Successful [number][number] and [currency][currency]
  writes carry a count including the final NUL. The [legacy copying
  functions][copy] provide a weaker guarantee. A non-null result implies
  some NUL within the destination, even when the source was truncated.
  A failure can leave the destination unterminated.

## Caller obligations

These are partial functional specifications for unsafe calls. They do
not establish pointer validity, lifetimes, memory permissions, alignment
or absence of aliases. For `WideCharToMultiByte`, pass `PCSTR::null()`
as the fallback and `None` as the used-default output. The generic
`Param<PCSTR>` bound does not expose a logical pointer projection, so
the first obligation is manual. For other generic inputs provide readable
terminated strings or the exact counted range required by the API.
A nonzero raw capacity in `LCMapStringA/W` needs a writable, disjoint
allocation of that many elements. When requesting numeric locale data,
ensure the destination can receive a DWORD. No contract fixes the user's
locale, the installed Unicode tables, the last-error value or the contents
of unspecified output on failure.

[rust]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/Globalization/mod.rs
[wide]: https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-widechartomultibyte
[norm]: https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-normalizestring
[idn]: https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-idntoascii
[fold]: https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-foldstringw
[cmp]: https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-comparestringex
[ord]: https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-comparestringordinal
[find]: https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-findstringordinal
[nls]: https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-findnlsstringex
[map]: https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-lcmapstringex
[localea]: https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-getlocaleinfoa
[localeex]: https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-getlocaleinfoex
[geo]: https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-getgeoinfoex
[scripts]: https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-getstringscripts
[number]: https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-getnumberformatex
[currency]: https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-getcurrencyformatw
[copy]: https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-lstrcpynw
