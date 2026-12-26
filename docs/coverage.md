# Windows coverage and verification

The [survey](windows-inventory.md) inventories all 671 generated modules in
`windows = 0.101.0`. Use the ledgers below together. They measure different
parts of the work and have different denominators.

| Question | Ledger | Counting rule |
| --- | --- | --- |
| Which declarations exist? | [Projection inventory](windows-inventory.md) and [CSV](../metadata/windows-inventory.csv) | Feature-gated declarations in the pinned Rust source, including unavailable target variants. Forwarders on separate types count separately. |
| Which have dedicated behavior? | [SDK coverage](sdk-coverage.md) | Cataloged Win32 and WDK functions, WinRT methods, flags, handle predicates and core status methods. |
| Which additional bindings have generated clauses? | [Projection guide](projection.md) and [CSV](../metadata/projection.csv) | The generator reserves dedicated declarations and classifies remaining callable items by the binding logic it recognizes. Trait operations and value predicates have separate counts. |
| Which items still need contracts? | [Unmodeled paths](../metadata/unmodeled.txt) | Free functions and inherent methods outside the recognized families. A modeled path may still lack precise success, payload or resource guarantees. |
| Which free functions can the property compiler run? | [Testability](testability.md) | One backend decision per free function in the [catalog](../metadata/contracts.json). |
| What ran on Windows? | [Native runner](native-runner.md) and [recorded campaigns](#recorded-campaigns) | Observations from particular builds, architectures and commits. |

The [feature guide](../README.md#use-from-another-crate) explains how to
select domains. The [WinRT and WDK guide](beyond-win32.md) covers provider
assumptions, companion crates and execution context.

## Reading the testability ledger

[Each dedicated free function](testability.md) links to its original Win32 or WDK namespace.
The [test compiler](../runner/codegen/mod.rs) selects a reviewed adapter by
qualified path and signature, then attempts to generate its checks.
The [decision record](../metadata/testability.json) explains which input,
result or clause blocked generation. Clause indices are one-based within
each kind in the [complete catalog](../metadata/contracts.json).

- **Executable** means the backend implements every precondition and postcondition.
- **Partial** means the backend checks all preconditions and a nonempty subset of
  postconditions. The ledger records a reason for every omitted postcondition.
- **Verification only** means the generator emits no call. A missing input adapter
  or an unsupported precondition blocks even otherwise executable guarantees.

The compiler tests exercise partial generation with synthetic clauses.
The [native runner](native-runner.md) also uses separate monitors and
owned-resource scenarios. A function without a CLI adapter can therefore
have evidence from another campaign.

## How to interpret the counts

A flag contributes one inherent method and five trait operations. Only the
inherent method belongs in the survey's method denominator. The core status methods
and [Error and HSTRING bridges](winrt-values.md#error-and-string-bridges)
refer to items outside the generated Windows modules. The
`dedicated` column in the [projection CSV](../metadata/projection.csv)
already includes the corresponding surveyed items from the SDK ledger.
Adding the two ledger totals would count these twice. Extra bounds,
`GetMany` guarantees and WinMD requirements strengthen existing entries.

A successful `Ok` result for a [handle-returning function](win32-results.md)
can exclude a sentinel. It cannot by itself establish ownership. A
[projection contract](projection.md) may only bound the error code on
`Err` or restrict inputs to a range representable by the native ABI.
A constructor clause can record the captured closure while leaving
callback timing and frequency open. A [WinRT method](winrt-values.md)
can determine every returned component on success and still allow failure
on every call. Read the actual clauses before relying on stronger properties.

| Evidence | Checks | Remaining obligations |
| --- | --- | --- |
| Binding identity | [Catalog and signature checks](bindings.md), [pinned WinMD](winmd.md), [generated source](../scripts/projection.py) | Check aliases, target guards and return shaping when changing the binding pin. No ABI equivalence with `windows-sys` is assumed. |
| Direct attachment | [Independent consumers](../tests/consumer), [negative controls](../scripts/check-consumer.sh), [per-group checks](../scripts/check-external.py) | Verify imported clauses in Coma. Translation alone leaves proof obligations open. |
| Data and resources | [Values](value-models.md), [geometry](extended-geometry.md), [resource histories](resource-models.md), [allocation](extended-io.md), [synchronization](synchronization.md), [streams](streams.md), [async](winrt-async.md) and [WDK](wdk-operations.md) | Supply valid permissions and establish which events actually happened. A model lemma counts separately from a binding contract. |
| Source review | [SAL](sal.md), [ReactOS cases](reactos.md), [status mappings](extended-foundation.md) | Review the API documentation, projections and preconditions. Missing annotations leave behavior open. |
| Native tests | [CLI](../README.md#run-on-a-windows-vm), [Automation](extended-com-network.md), [flags](flags-consumer.md) and [WinRT](winrt-values.md) | Check which inputs, guards, hosts and implementations the campaign exercised. No live driver execution. |
| Packaging | [Git dependency](../specs/README.md), [release comparison](../scripts/check-erasure.sh) and isolated package build | Code and relocation comparisons cover selected Windows x64 GNU examples. Other targets require their own checks. |

The [synthetic scaling suite](scale.md) measures transport and name
collisions. It contributes no Windows coverage. The [proof workflow](../.github/workflows/proofs.yml)
runs [the named consumer goals and model lemmas](../scripts/prove.sh)
under the selected assumptions. A proof about a caller cannot certify
the operating system or a custom WinRT implementation.

## Behavioral coverage and open work

| Area | Implemented | Open |
| --- | --- | --- |
| Foundation and arithmetic | [Error translation, release conventions, SID sizes, modules and resources](extended-foundation.md). `MulDiv` scaling, unique nearest rounding with ties away from zero in the portable range | Last-error history, all status codes, asymmetric minimum integer cases and platform-specific overflow behavior |
| Text and globalization | [Encoding, IDN, normalization, comparison, locale and formatting](extended-text.md). Exact counted UTF-8 conversions and output observations, locale names and [ICU properties, UTF-16 operations and conversions](win32-icu.md) | Full Unicode tables, arbitrary code pages, linguistic equivalence and exact contents on all inputs |
| Time and geometry | [Clocks, calendar, format and zone APIs](extended-time.md). [Half-open rectangles, intersection, bounding union, offsets, inflation, GDI modes and regions](extended-geometry.md) | DST transition histories, wall clock monotonicity, rasterized results and UI lifetimes |
| Graphics | [GDI+](gdiplus-contracts.md) status domains, input dimensions, selector values, buffer bounds and selected shape constraints | Actual rasterization, device state and pointer permissions |
| Memory | [Heap, local/global blocks, virtual memory and mappings](extended-resources.md), plus [heap growth, locks and mapped-view lifetimes](extended-io.md) | Allocation permissions, aliasing and deallocation state across real sequences |
| Storage and files | [Metadata, file opens, path buffers, enumeration](extended-resources.md), [volumes, pipes, console and completion ports](extended-io.md). Native directory counts and first NUL, sharing and [cancellation histories](resource-models.md) | File contents, transfer counts through raw output pointers, native asynchronous fixtures |
| Threading | Processor counts and groups, [IDs, priorities, events, mutexes, semaphores, timers and wait results](extended-resources.md) and [ownership transitions](synchronization.md) | Scheduling, fairness and lifetime protocols across threads |
| Network | Four exact byte-order functions, interface-index projection, [socket creation and transfers](extended-com-network.md), [readiness, address conversion, lookup and HTTP helpers](extended-internet.md), [WinSNMP output descriptors and bindings](win32-snmp.md) | Live network and protocol state, asynchronous transfer lifetimes and service-dependent responses |
| WinRT | [Values and objects](winrt-values.md), [streams](streams.md) and [async histories](winrt-async.md) | Activation, provider behavior and device availability for specific hosts |
| WDK | [Bitmap and SID models, native operations and filtering](wdk-operations.md) | Kernel object lifetimes, execution levels, synchronization and driver fixtures |
| COM | [Apartment initialization results and OLE conversions](extended-com-network.md), [object identity, credits and apartment depth](resource-models.md) and COM flag groups | Apartment balancing across callbacks, precise interface ownership, structured storage and union payloads |

External contracts constrain observations on valid calls. They do not make
unsafe operations safe. Some allow zero or an error on every input. Some
classify only the ASCII subset or a small set of status codes. Independent
attachment checks establish that Creusot imports the stated clauses.
Solver success establishes caller properties under those assumptions.
Windows samples can refute a claim on a particular build.

## How to verify a change

Run the [portable checks](../README.md#run-locally) with the locked
workspace and WinMD dependencies cached. After editing a dedicated
declaration or adapter, [refresh the snapshots](../README.md#how-the-generator-decides-what-to-test).
Inspect the source and ledger diffs, especially newly required inputs,
changes to availability and generated test clauses. Recheck the
[SDK](sal.md) and [ReactOS](reactos.md) inputs locally when changing pins.

With the pinned Linux Creusot 0.16.0 toolchain and Windows GNU target,
run the checks relevant to the changed family.

```sh
bash scripts/check-consumer.sh
python3 scripts/check-external.py --consumer
python3 scripts/check-flags-consumer.py
python3 scripts/check-handles.py --consumer
python3 scripts/winrt_values.py --consumer
python3 scripts/check-projection.py --list
python3 scripts/check-projection.py
bash scripts/check-scale.sh
```

For a narrower check, `python3 scripts/check-external.py --group wdk-native`
selects one dedicated group. The [binding guide](bindings.md) explains
the group names. Generated projections are translated in separate batches.
Use `--batch 0` for the first batch or `--shard 1/2` and `--shard 2/2`
for complementary jobs. Run `bash scripts/prove.sh` with Why3find and the
provers. Check erasure and packaging with MinGW binutils and stable Cargo.

```sh
bash scripts/check-erasure.sh
cargo package --locked -p windows-creusot --target x86_64-pc-windows-gnu --features desktop-contracts,all-models,flags-foundation,winrt-foundation,winrt-ui,flags-runtime-storage,flags-wdk,handles-wdk
```

On Windows run `python scripts/test-flags.py`, the [Automation test](extended-com-network.md)
and the [VM campaign](../README.md#run-on-a-windows-vm). The CI campaign
requires 10,000 calls per CLI function per host and an active observation
for every selected postcondition. Use [the WinRT fixture](winrt-values.md)
on a provisioned Windows client. Its native results have a separate scope.

## Recorded campaigns

The figures below apply only to the named revisions. Newly added
declarations, generated projections and model goals need fresh evidence.

### Counted text, rounding and conversion boundaries

The [b48e605](https://github.com/WilliamRagstad/windows-creusot/commit/b48e60515e2d92dcbd645d8f724addfa416d6e7e)
campaign used seed 42 on both hosts. The reports match apart from the
platform fields. This repeats the same inputs across two builds.

| Host and job | CLI report | Active clauses | Failures | OLE tests | Flag types |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Server 2022 x64, 20348.6019](https://github.com/WilliamRagstad/windows-creusot/actions/runs/51857658552/job/160325054499) | [730,000 calls](../metadata/campaigns/b48e605/windows-20348.json) | 172/172 | 0 | 55/55 | 985/985 |
| [Server 2025 x64, 26100.34034](https://github.com/WilliamRagstad/windows-creusot/actions/runs/51857658552/job/160325054823) | [730,000 calls](../metadata/campaigns/b48e605/windows-26100.json) | 172/172 | 0 | 55/55 | 985/985 |

Each host recorded 826,359 active postcondition evaluations. The least
frequent guard fired 226 times. The exact UTF-8 count relation ran 10,000
times and the UTF-16 write relation ran 3,351 times. The locale-name
terminator was checked 7,016 times. Each of the 55 OLE tests used 31
deterministic inputs and 512 seeded property cases outside the CLI.
The [proof job](https://github.com/WilliamRagstad/windows-creusot/actions/runs/51857658536)
proved 22 consumer goals and 45 model lemmas on that revision.

### Earlier campaigns

The [8bae9e9](https://github.com/WilliamRagstad/windows-creusot/commit/8bae9e95901802c3dff28c03f5ca23ffc2f7127c)
Windows jobs ran these campaigns with seed 42. The archived reports contain
the original signatures, clauses and per-clause activation counts. They came
from the two Windows jobs, independent of the Linux flag inspection that
subsequently needed a correction for leading underscores in Coma type names.

| Host and job | CLI report | Active clauses | Failures | OLE tests | Flag types |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Server 2022 x64, 20348.6019](https://github.com/WilliamRagstad/windows-creusot/actions/runs/51682802253/job/159762072965) | [730,000 calls](../metadata/campaigns/8bae9e9/windows-20348.json) | 136/136 | 0 | 34/34 | 854/854 |
| [Server 2025 x64, 26100.34034](https://github.com/WilliamRagstad/windows-creusot/actions/runs/51682802253/job/159762072974) | [730,000 calls](../metadata/campaigns/8bae9e9/windows-26100.json) | 136/136 | 0 | 34/34 | 854/854 |

Each CLI campaign had 700,281 active postcondition evaluations. The least
frequently activated clause ran 366 times. Guarded clauses can be inactive
on some calls and multiple clauses can be active on a single call.
The two additional campaigns contributed 17,408 Automation calls and
2,623,488 flag assertions per host. The [solver run](https://github.com/WilliamRagstad/windows-creusot/actions/runs/51682802091)
proved 19 consumer goals and 18 model lemmas on that revision.

The original [seven-function baseline](https://github.com/WilliamRagstad/windows-creusot/actions/runs/51677281436)
ran 70,000 calls on each of Server 2022 and 2025 x64. The
[70-function expansion](https://github.com/WilliamRagstad/windows-creusot/actions/runs/51680997843)
ran 700,000 calls per host on 20348.6019 and 26100.34034, activated
all 110 postconditions on both and found no disagreement. The matching
seed 42 intentionally reuses the same generated input sequence across builds.
These figures describe the linked revisions only. Consult the
[conformance](https://github.com/WilliamRagstad/windows-creusot/actions/workflows/windows.yml)
and [proof](https://github.com/WilliamRagstad/windows-creusot/actions/workflows/proofs.yml)
histories for the current revision.

## Adding another domain

1. Locate the exact Rust item and compare its signature, safety requirements
   and return projection with the underlying WinMD entry. Keep the fully
   qualified Rust path as its identifier and record the binding version.
2. Add a feature in [the spec manifest](../specs/Cargo.toml) forwarding
   only the required upstream modules. Register a namespace file once in
   [the catalog](../specs/src/catalog.rs). Place the dotted `win32_spec!`
   block under [windows](../specs/src/windows) in the projected
   namespace. Keep method declarations in their own catalogs and reusable
   logic in the model modules.
3. For an executable declaration, inspect all permitted inputs and native
   side effects before adding a typed call adapter. State the expected
   behavior only in the contract. The generator records unreviewed calls
   as verification-only. A missing input adapter blocks native execution
   until the runner can construct, observe and clean up resources safely.
4. Regenerate the projection files after adding a dedicated path. Review
   the corresponding [namespace row](../metadata/projection.csv). Run
   `python3 scripts/check-external.py --consumer` to verify every
   imported clause in generated independent callers. Test the selected
   feature alone and with the other domains. Refresh the inventories and
   review the generated changes to both ledgers.

A future `cargo xtask` could put inventory, candidate extraction and
drift checks behind one developer command. The current checks run directly
and independently. No application build depends on the maintenance tools.
