# Handle sentinel methods

The [checked catalog](../metadata/handles.json) covers all 228 public
`is_invalid(&self)` methods found in the pinned
[Rust projection](https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows).
Win32 supplies 221 types in 74 namespaces and WDK supplies seven in four
more. The 185 raw-pointer wrappers and 43 integer wrappers each have an
[external specification](../specs/src/handles/catalog.rs).

## What the method means

`is_invalid` compares the stored word with particular sentinel values.
The method is total even when the value has never named a live object.
Pointer comparisons inspect the address, without reading the pointee.

| Binding representation | Returned predicate | Types |
| --- | --- | ---: |
| Raw pointer | Null or all address bits set | 144 |
| Raw pointer | Null only | 41 |
| Signed or unsigned word | Zero only | 26 |
| Signed word | Zero or −1 | 14 |
| Unsigned word | Zero or the maximum value of that width | 2 |
| `SOCKET` | `usize::MAX` only | 1 |

For example, the Winsock projection allows a zero `SOCKET` to pass this
test. A Foundation `HANDLE` whose address has every bit set fails it.
The pseudo-handle from `GetCurrentProcess` illustrates why this comparison
cannot determine whether a particular Windows call can use the value.
Neither outcome establishes ownership, rights, liveness, object identity or
the correct release API. Keep those conditions in the
[resource model](resource-models.md) and the caller's safety argument.

The WDK types `POHANDLE`, `PFLT_CONTEXT` and four NDIS handles test only
for null. The offline registry's `ORHKEY` also rejects the all-ones
address. Contracts express that address as `usize::MAX`. Constructing
`INVALID_HANDLE_VALUE` from the upstream constant would require an
integer-to-pointer cast that Creusot 0.16 cannot translate.

## Choose a feature

| Feature | Types | Feature | Types |
| --- | ---: | --- | ---: |
| `handles-foundation` | 11 | `handles-globalization` | 1 |
| `handles-network` | 9 | `handles-storage` | 18 |
| `handles-system` | 37 | `handles-services` | 6 |
| `handles-com` | 4 | `handles-security` | 35 |
| `handles-graphics` | 13 | `handles-media` | 26 |
| `handles-ui` | 27 | `handles-shell` | 7 |
| `handles-devices` | 27 | `handles-wdk` | 7 |

The `all-handles` feature selects all 14 groups.

Use `handles-network`, for example, to verify an ordinary call to
`socket.is_invalid()` on the original Winsock type. Import the specification
crate with `#[cfg(creusot)] use windows_creusot as _;`. Enable only the
needed features to keep upstream compilation small.

## Reproduce the checks

After fetching the locked dependencies, run the source check with Python
3.11 or newer. The second command also requires the pinned Linux Creusot
translator and the Windows GNU target.

```sh
python3 scripts/check-handles.py
python3 scripts/check-handles.py --consumer
```

The [source check](../scripts/check-handles.py) inspects the upstream
representation, method signature and complete comparison body. It rejects
unknown combinations, unaccounted methods and missing binding modules.
Review source changes before regenerating with `--write`.
The downstream check translates four independent feature sets. For each
method it checks that a strict caller imports the expected postcondition
on the correct binding type. No OS calls are required. These methods are
outside the native and flag test counts.
