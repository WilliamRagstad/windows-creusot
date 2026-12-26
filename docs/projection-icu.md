# ICU status and UTF-16 projection

`scripts/projection_icu.py` contributes input conditions to the opt-in
`Win32_Globalization` projection for windows 0.101.0. The generator excludes
[dedicated ICU contracts](win32-icu.md) first. On this pin the rule covers 586
additional free functions with 2,633 preconditions.

## Domain

The [SDK's ICU error convention](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/icu.h#L5697-L5720)
uses an in/out error cell. For the projected `UErrorCode(pub i32)`, the rule
requires a non-null address, four-byte alignment and room for four bytes
without wrapping. These checks require the same typed parameter in the public
signature, the linked ICU C declaration and the argument forwarded to that
slot. The recognized imports are `icu.dll`, `icuuc.dll` and `icuin.dll`.

For 169 functions, 217 UTF-16 buffers have a directly forwarded length or
capacity expressed in code units. The rule selects explicit nonnegative
counts, excluding the optional −1 convention for terminated strings. A
positive count requires a non-null, two-byte-aligned pointer. The half-open
range of twice that many bytes must fit the address space and leave the
error cell untouched. All arithmetic uses mathematical integers. A zero
count imposes no general nullability conclusion on the API.

[Normalization](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/icu.h#L25141-L25206)
requires separate buffers. The three normalization and append rules require
disjoint address intervals. The two append rules also bound the initial
length by the first buffer's capacity. For
[`udat_setSymbols`](https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/icu.h#L38474-L38496),
the mutable value pointer carries input text. An offset after a source limit
does not qualify as a length.

## Scope of the checks

These are necessary address and shape checks within a selected call domain.
Callers must still establish live allocations, initialization, access
permissions, API-specific aliasing constraints and valid ICU objects. They
must also satisfy any format, callback and variadic argument requirements.
A non-null address alone cannot establish that the stored status passes
`U_SUCCESS`. Some ICU routines return immediately on an existing error.
Accordingly this rule makes no claim about the result, status, output
contents or whether an operation ran.

## Verification

Run `python3 scripts/test_projection_icu.py` for fixture tests. To include
the SDK census, supply paths to the exact header and Rust module.

```sh
ICU_HEADER=../headers/um/icu.h \
WINDOWS_GLOBALIZATION_RS="$WINDOWS_CRATE/src/Windows/Win32/Globalization/mod.rs" \
python3 scripts/test_projection_icu.py
```

The optional test checks the header's SHA-256 digest, the unreviewed call
count, C arity, status slot and the adjacent C pointer and integer types
for every matched buffer. The digest corresponds to the unmodified
`win32metadata` revision linked above.
