# Checking native WinMD signatures

The standalone [WinMD checker](../tools/winmd) compares the CLI functions’ x64 imports with
a [reviewed snapshot](../tools/winmd/snapshot.json). It pairs each native row
with its full Rust ID and projected signature from
[bindings.json](../metadata/bindings.json). Run the [Rust binding check](bindings.md)
as well to compare those signatures to the actual `windows` sources.

The checker has its own Cargo workspace and lockfile. Neither the specification
crate nor its test runner depends on it. It runs on a non-Windows host and needs
no installed Windows SDK. To populate an empty local Cargo cache once, run
`cargo fetch --locked --manifest-path tools/winmd/Cargo.toml` with registry access.
With that cache available, run the checks offline from the repository root.

```sh
cargo run --locked --offline --manifest-path tools/winmd/Cargo.toml
cargo test --locked --offline --manifest-path tools/winmd/Cargo.toml
```

## Input and scope

Microsoft's `windows-default = 0.101.0` embeds
[Windows.Win32.winmd](https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/default/Windows.Win32.winmd)
at the same source revision as the Rust bindings. The file's SHA-256 is
`5aa6e36ff055c0ed91905ffbcecb82105247de95c1208ce8031a0a9cbee11782`.
Cargo pins the package checksums in the tool's lockfile. No WinMD binary is
checked into this repository.

The checker uses `windows-metadata = 0.101.0` to select x64 rows by native name
in the flat `Windows.Win32` namespace. Missing or ambiguous names fail the check.
The snapshot records the DLL, entry point, ordered native parameter names and
types, direction and optional flags, decoded buffer relationships, and return
type. It preserves typedef names. The Rust projection is reviewed alongside
these fields. The check does not derive Rust types or prove the projection is
sound.

Two examples of decoded output buffer relationships illustrate where review matters.

| Function | Optional output | Element count |
| --- | --- | --- |
| `LCIDToLocaleName` | `lpName` | `cchName` |
| `MultiByteToWideChar` | `lpWideCharStr` | `cchWideChar` |

For `MultiByteToWideChar`, the input `lpMultiByteStr` has unspecified direction
and no decoded buffer relationship in this file. A null buffer field means that
the reader returned no relationship. It gives no evidence that an unbounded
read is safe. Assess lengths, initialization and success conditions separately
using the binding implementation, documented guarantees and tests.

## Reviewing changes

The tool only reads its inputs. To compare a proposed update without modifying
the snapshot, use the following command.

```sh
cargo run --locked --offline --manifest-path tools/winmd/Cargo.toml -- --print \
  | diff -u tools/winmd/snapshot.json -
```

When updating `windows`, align the two metadata package versions, lockfile,
source revision and version check with the reviewed binding inventory. Review
both sides of the diff before replacing the snapshot. Changes to native buffer
metadata warrant a separate review of the affected contracts.

## Projected input requirements

The second executable emits the full x64 import table through standard output.
It reuses the locked metadata. The [namespace generator](../scripts/projection.py)
joins the records with Rust imports and writes the derived call restrictions.

```sh
cargo run --locked --offline --manifest-path tools/winmd/Cargo.toml --bin obligations
```

[Matching rules and examples](projection.md) describe what the generated
preconditions establish and which memory and lifetime obligations remain.
The flat table contains some shared imports used by WDK. It does not contain
a complete kernel import catalogue.
