# Win32 text and locale contracts

## Executable contracts under `globalization`

### Strict conversion

The [counted conversion](../specs/src/windows/Win32/Globalization/conversion.rs)
uses `CP_UTF8` with `MB_ERR_INVALID_CHARS`. For a nonempty source, the
[UTF-8 model](../specs/src/models/utf8.rs) relates two sequences by partitioning
both into the same series of Unicode scalars. Each scalar consumes its
shortest legal byte sequence and either one non-surrogate UTF-16 unit or
one high/low pair. The boundary witnesses must cover both entire sequences.
This follows [Unicode D91 and D92][unicode] and [RFC 3629 §4][rfc].
An embedded NUL counts as one unit. No normalization or extra terminator
is permitted. The reverse conversion shares this relation on success.

| Input bytes | Capacity in UTF-16 units | Required return | Required prefix |
| --- | ---: | ---: | --- |
| `61 00` | 0 | 2 | Query |
| `61 00` | 1 | 0 | Unspecified |
| `61 00` | 4 | 2 | `0061 0000` |
| `F0 9F A6 80` | 2 | 2 | `D83E DD80` |
| `C0 00` | 0 | 0 | Invalid UTF-8 |

The [SDK declaration][sal-conversion] guards the writable prefix with
`_Success_(return != 0)`. Its `cbMultiByte == -1` rule does not apply to
the Rust slice binding. [Microsoft’s API description][multi] supplies the
strict invalid-input, size-query and explicit-length semantics. Supply
distinct source and destination addresses even for a present empty slice.
Use `None` for the exact query guarantee in the table. An empty slice can
share the input address, so the contract also permits failure for `Some([])`.
The generated caller uses independent allocations. The model assumes modern
Windows Unicode behavior and a functioning NLS subsystem.

The [indexed ReactOS cases](reactos.md) check the three `61 00` cases and
`C0 00`. The [monitor tests](../runner/src/runtime.rs) replay these four
observations and reject a changed return. On Windows they also call the
actual binding. Additional mutations exercise invalid continuations,
overlong forms, truncated input, surrogates, a scalar above the Unicode
maximum, changed code units, missing writes, incorrect counts and an
always-zero implementation. No contract claims that bytes after the
returned prefix or on failure retain their previous contents.

### Locale names

[LCIDToLocaleName][lcid] accepts the predefined user-default locale and zero
flags. A query and any capacity of at least `LOCALE_NAME_MAX_LENGTH` require
a positive count under those conditions. The [SAL declaration][sal-name]
provides the optional capacity. The size guarantee additionally relies on
the documented locale limits, supported identifier, flags and error cases
under normal NLS operation. The [related ReactOS observation](reactos.md)
uses a resolved identifier and cannot justify that guarantee on its own.

For [user][user] and [system][system] defaults a maximum-sized destination
also suffices. For all three APIs and [GetLocaleInfoW][locale] requesting
`LOCALE_SNAME`, the [wide output model](../specs/src/models/wide.rs) requires
a successful write to have its first NUL exactly at the returned count
minus one. The concrete name remains environment-dependent. Separate calls
need not see the same locale.

### How model checks are generated

The [compiler](../runner/codegen/logic.rs) follows the captured definitions
of `strict_count`, `strict_write`, `terminated`, `terminated_output`,
`path_written` and `temp_path_written`. The count, capacity, terminator
and final backslash checks come directly from their bodies. An edit to a
helper rebuilds its callers. The runner retains the actual post-call slice
and includes its units in a failure witness.

The unbounded partition in `transcodes` needs a witness. Each valid UTF-8
sequence determines exactly one UTF-16 sequence. The [UTF-8 adapter](../runner/codegen/utf8.rs)
uses Rust's checked decoder and encoder to produce that witness and
evaluates the remaining conjunct against it. An invalid sequence has no
witness. This distinction matters under negation in the zero-count case.
For a supplied prefix, the adapter compares the encoded sequence directly.

This optimization assumes the reviewed definitions of `transcodes`,
`byte_encoding` and `wide_scalar`. The compiler checks their module,
imports, signatures, attributes and Pearlite bodies before using it. A
mismatch disables the affected checks and appears in the testability
ledger. Review uniqueness and validity before updating the adapter.
The portable [property tests](../runner/src/runtime.rs) generate valid
scalars, malformed input, corrupted outputs and truncated observations.
Downstream applications contain no runtime decoder, buffer copy or assertion.

### ICU values

[ICU character properties][icu] specify the C0 and C1 ISO control ranges,
the decimal digit sentinel and radix conversion. The monitor distinguishes
valid and invalid ASCII digits for every base from 2 through 36, including
Latin letters and the corresponding fullwidth alphanumeric ranges.
The [mirror table][mirrors] exchanges `<` and `>`, while the
[paired-bracket table][brackets] leaves each unchanged. The two
[contracts](../specs/src/windows/Win32/Globalization/unicode.rs) cover
every ASCII input without assuming any particular revision of non-ASCII
mirroring data on the host.

## Additional contracts under `proof-text`

Enable `proof-text` for 33 more functions in `windows::Win32::Globalization`.
The [pinned Rust projection][rust] supplies the parameter types, optional
outputs and checked slice-length conversions. These declarations add 76
preconditions and 79 postconditions. A separate Creusot 0.16 consumer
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
  implies identical UTF-16 units. A proper prefix sorts before its
  extension on a successful case-sensitive ordinal comparison.
  [FindStringOrdinal][find] gives a same-length match. A successful
  case-sensitive forward or backward search returns the earliest or latest
  matching offset respectively, including when candidate matches overlap. A successful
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
[unicode]: https://www.unicode.org/versions/Unicode17.0.0/core-spec/chapter-3/
[rfc]: https://www.rfc-editor.org/rfc/rfc3629#section-4
[multi]: https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-multibytetowidechar
[sal-conversion]: https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/stringapiset.h#L118-L144
[sal-name]: https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/WinNls.h#L1982-L1986
[lcid]: https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-lcidtolocalename
[user]: https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-getuserdefaultlocalename
[system]: https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-getsystemdefaultlocalename
[locale]: https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-getlocaleinfow
[icu]: https://unicode-org.github.io/icu-docs/apidoc/released/icu4c/uchar_8h.html
[mirrors]: https://www.unicode.org/Public/17.0.0/ucd/BidiMirroring.txt
[brackets]: https://www.unicode.org/Public/17.0.0/ucd/BidiBrackets.txt
