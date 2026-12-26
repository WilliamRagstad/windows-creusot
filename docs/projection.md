# Reading a generated Windows contract

The [coverage table](sdk-coverage.md#all-surveyed-namespaces) accounts for
each free function and inherent method in the [671-module survey](windows-inventory.md).
The [module CSV](../metadata/projection.csv) includes empty namespaces and
conditional declarations. The [gap list](../metadata/unmodeled.txt) records
the fully qualified paths for which no rule was emitted. All counts describe
the pinned source before target filtering. An installed SDK or machine can
expose a different set of entry points.

## Select the declarations your caller uses

Enable the exact upstream feature with a `projection-` prefix for the
generated facts. A namespace that only organizes child modules may have
no such feature. Add the [dedicated features](../README.md#choosing-a-namespace)
you use. The generator always reserves their declarations to prevent overlapping
external specifications when Cargo combines features.

```toml
[dependencies]
windows = { version = "=0.101.0", features = ["Data_Json"] }
windows-creusot = { path = "../windows-creusot/specs", default-features = false, features = [
  "projection-Data_Json", "winrt-json"
] }
creusot-std = "=0.16.0"
```

Import the specification crate into the verification build. The
[example client](../tests/consumer/src/projection.rs) also exercises generic
interfaces, locally constructed delegates, Windows handles and WDK enums.

```rust
use creusot_std::prelude::*;
use windows::Data::Json::{IJsonValue, JsonValueType};
use windows_creusot::winrt_error::code;

#[ensures(match result { Ok(_) => true, Err(e) => code(e).0@ < 0 })]
pub fn tag(v: &IJsonValue) -> windows::core::Result<JsonValueType> {
    v.ValueType()
}
```

This caller can rule out a positive HRESULT on the error branch. The
contract alone cannot rule out a provider that always returns E_FAIL,
prove successful parsing, or determine the tag of an arbitrary object.
See the [dedicated WinRT contracts](winrt-values.md) for examples where
successful values and object properties are specified.

## What each category means

Each callable declaration belongs to one column. The counts for individual
preconditions and trait methods are separate.

| Category | Evidence and scope |
| --- | --- |
| Dedicated | An individual or family specification in the catalog, including flag containment, sentinel tests and selected object methods. Inspect its actual preconditions and postconditions. |
| Conversion | A recognized return path in the [Rust projection](../scripts/projection.py). An error code is constrained only when the method returns an error. Some declarations also have input bounds. |
| Input only | One or more restrictions on a supported call. No promise about return value, writes, status or ownership transfer. |
| Constructors | The pinned implementation stores a Rust callback in DelegateBox or a borrowed implementation in ScopedHeap. The logical views remember the value at construction. Rust controls the borrow lifetime. |
| No contract | The generator has insufficient information or cannot safely express the current signature. This includes some target variants, raw identifiers unsupported by Creusot 0.16, and many stateful C calls. |

Under the [pinned HRESULT implementation][hresult], a failed HRESULT is
negative. The [projection predicates](../specs/src/projection/mod.rs)
distinguish the following paths.

| Binding code | Permitted code on Err |
| --- | --- |
| HRESULT checked by `ok` or `map` | Negative |
| HRESULT followed by a fallible interface conversion, or activation | Negative or zero |
| BOOL checked against the thread error | Negative or zero |
| Direct interface conversion with only a null check | Zero |

A successful native return with a null interface can produce
`Error::empty()`, whose observable code is zero. Factory dispatch assumes
[conforming activation][factory] with a valid factory on a successful
lookup. Interface casts and method signatures assume conforming COM ABI
implementations. A custom provider that violates those rules is outside
this model. The successful `GetMany` bound additionally assumes a
[conforming vector provider][vector]. The wrapper forwards the provider's
reported count. There is no independent runtime check here.

### Length conversions and pointer domains

The [input extractor](../scripts/projection_inputs.py) checks generated
`len().try_into().unwrap()` calls against the corresponding ABI parameter.
For example, DrawTextA accepts a Rust slice but uses an i32 length, while
BluetoothGATTGetCharacteristics uses u16 and IDMLDevice::Evict uses u32.
The binding can panic on narrowing, even when it exposes an otherwise safe
Rust interface. A recognized length bound addresses that conversion only.

The [x64 WinMD reader](winmd.md) provides additional evidence when DLL,
entry point, arity and every native parameter name in order match a unique
row. The generator distinguishes reserved inputs, optional pointers,
byte counts and element counts. For a known nonzero extent it can require
a non-null pointer and a half-open range that fits in the address space.
A zero count does not itself require an address. A selected call domain
can exclude legitimate special modes such as an optional size probe.

A pointer passing these checks may still be dangling or misaligned. The
caller must supply initialization, accessible storage, disjointness where
required, and lifetime and thread or IRQL evidence. See [resource
permissions](resource-models.md), [WDK operations](wdk-operations.md),
[SAL evidence](sal.md) and [the scope of native checks](testability.md).
No interpretation here authorizes arbitrary calls by the test runner.

## Additional call domains

The same projection features provide more specific facts for selected
[ICU](projection-icu.md), [OpenGL](projection-opengl.md),
[Direct3D](projection-d3d.md), [network](projection-network.md),
[storage](projection-storage.md), [recovery](projection-recovery.md),
[system](projection-system.md) and [driver](projection-wdk.md) APIs. For
example, shader slots have a hardware budget beyond the integer width of
the count argument, and a normalized string's writable UTF-16 span must
remain disjoint from its status cell. These restrictions select modes
that callers can reason about. A program outside the chosen domain needs a
separate contract, even when Windows accepts it.

The [independent consumer](../tests/consumer/src/domains.rs) checks that
the compiler actually imports the clauses. No driver or GPU entry point
executes in this test.

## Values and releases

The [numeric ledger](../metadata/numeric-domains.csv) counts aliases and
distinct pairs separately. For instance,
`windows_creusot::projection::known::Data_Json::named_JsonValueType`
recognizes exactly the locally declared values in the pinned module.
Future values, combined masks, reserved values and accepted values for a
specific call are different questions. Clone preserves the logical value
of supported wrappers, copyable records, unions and interface references.
For a reference this preserves identity. Default gives zero or a null
pointer for the reviewed tuple wrappers. Neither result grants ownership.

Each [Free implementation](../metadata/releases.csv) is matched against
its guard, native closer, argument order and discarded status. The
external postcondition preserves the wrapper bits. The parallel
[release protocol](../specs/src/projection/ownership.rs) describes the
caller's evidence. For example, `known::Win32_Foundation::free_HANDLE`
uses the binding's null and minus-one guard. A sentinel skips the call.
Otherwise the caller needs an owned ticket without outstanding uses.
The transition consumes that right, retaining the generation and identity.
A second attempt is excluded. Confirming release requires an independent
observation. Recycling the numeric value requires a fresh incarnation.

The caller supplies one consistent history and the correct closer for the
acquisition source. The binding's choice of closer can be wrong for a
borrowed, pseudo, stock or specially acquired value. The generic history
does not reconstruct a discarded status, synchronize threads, or create
a linear permission from a copied handle.

## Regeneration and validation

Fetch both locked dependency sets before checking offline. The generator
checks the windows-rs revision, reconciles each module with the survey and
rejects stale paths or double counting across dedicated declarations.

```sh
cargo fetch --locked
cargo fetch --locked --manifest-path tools/winmd/Cargo.toml
python3 scripts/projection.py
python3 scripts/projection_values.py
python3 scripts/check-coverage.py
python3 scripts/check-projection.py --list
bash scripts/check-consumer.sh
```

After reviewing an upstream or catalog change, use `--write` on the two
generators and then on the coverage checker. The translation driver uses
the [pinned Creusot toolchain](coverage.md). Run one zero-based batch, one
one-based shard, or all batches by omitting the selector.

```sh
python3 scripts/check-projection.py --batch 0
python3 scripts/check-projection.py --shard 1/8
```

Each batch translates the specification crate on x86_64-pc-windows-gnu.
A single large namespace can exceed the batch size target. Use independent
target directories for concurrent shards. A translation checks bindings
and types. Inspecting imported clauses in a downstream caller, discharging
proof obligations, and exercising a real Windows implementation are
separate checks.

[hresult]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/result/src/hresult.rs
[factory]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/core/src/imp/factory_cache.rs
[vector]: https://learn.microsoft.com/uwp/api/windows.foundation.collections.ivector-1.getmany
