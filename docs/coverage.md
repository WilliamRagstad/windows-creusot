# Roadmap and Windows coverage

See the [Windows survey](beyond-win32.md) for all 18 WinRT roots, WDK boundaries,
companion crates, verification priorities and missing runtime adapters.

[The generated namespace inventory](sdk-coverage.md) covers all 335 Win32
modules in Microsoft's `windows = 0.101.0` projection, with zeroes for
uncovered areas. We target Creusot 0.16.0. The [feature guide](../README.md#use-from-another-crate)
explains how to import only the domains a caller uses. Default features are empty.

## Reading the testability ledger

[Each free function](testability.md) links to its original Win32 or WDK namespace.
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

The current catalog has 128 fully executable functions, no partial tests and
360 verification-only functions. The compiler tests exercise partial generation
with synthetic clauses. The ledger describes eligibility, while the Windows
campaigns below provide runtime evidence. Method families have separate checks.

## How to interpret the counts

**6,636 external specifications** cover **486 Win32 free functions**,
**two WDK free functions** and **6,148 methods** across the Rust projection and its core types.
The free functions contain 445 preconditions and 776 postconditions.
The [full inventory](windows-inventory.md) includes all 671 projected modules.
Method coverage includes 128 WinRT mask types, three WinRT static helpers,
one WDK mask and seven WDK handle predicates. Each mask contributes one
inherent method and five trait operations.

| Unit | Count | Evidence |
| --- | ---: | --- |
| Functions in `wincheck` | 73 | [Signatures](../metadata/bindings.json), [60 preconditions and 172 postconditions](../metadata/clauses.json), [native metadata](winmd.md) and generated Windows campaigns |
| OLE conversions | 55 | [Original specs](../specs/src/windows/Win32/System/Ole/automation.rs), [separate Windows tests](../runner/tests/automation.rs) and a required success observation per API |
| [WDK bit scans](../specs/src/windows/Wdk/System/SystemServices/bit_scan.rs) | 2 | Six postconditions specify both bit indices, including the zero-input sentinel. Verification only |
| Other Win32 free functions | 358 | [Reasons by function](testability.md) explain why each has a strict Creusot caller only |
| WinRT static methods | 3 | [GUID equality and empty value](../specs/src/windows/Foundation/guid_helper.rs), [color channels](../specs/src/windows/UI/color_helper.rs). [Downstream proofs](../tests/consumer/src/winrt.rs) cover successful results. Native invocation requires an activation adapter |
| Flag methods | 5,910 | [985 projected types](flags-consumer.md) × six operations, exact source checks, downstream formulas and Windows property tests |
| Handle methods | 228 | [Sentinel comparisons](handles.md) on Win32 and WDK wrappers. A non-sentinel handle conveys no authority or lifetime |
| Status methods | 7 | [Original methods](../specs/src/models/value.rs) and [independent proofs](../tests/consumer/src/lib.rs) |

The model tree contains 205 open logic functions, including 46 lemma goals.
The proof workflow requires each file and checks the resulting goals.

| Area | Lemmas |
| --- | ---: |
| [Values](value-models.md) and [geometry](extended-geometry.md) | 14 |
| [Bounds, handle generations, socket shutdown, overlapped I/O, COM and apartments](resource-models.md) | 14 |
| [Allocation and file sharing](extended-io.md) | 7 |
| [Synchronization](synchronization.md) | 6 |
| [WinRT streams](streams.md) | 5 |

The 1,000 [synthetic functions](scale.md) used for scaling and name collision tests
contribute nothing to these totals. Proof-only state transitions require actual
observations, permissions and a consistent history. The caller must connect
them to native operations. A proof of a transition lemma does not certify the OS.

## Phase acceptance

| Phase | Current checks | Limits |
| --- | --- | --- |
| P0 · Direct calls | [Independent workspace](../tests/consumer) uses the upstream bindings. Negative controls remove the import and dependency in turn. [Release comparison](../scripts/check-erasure.sh) covers 15 Win32 calls plus flag and status operations | Windows x64 GNU objects, including machine code, relocations and section sizes. Compile time and other targets can differ |
| P1 · Structure | Dotted `win32_spec!` modules expand to native `extern_spec!`. [Exact path and feature checks](bindings.md) guard the [unified catalog](../specs/src/catalog.rs) | New native adapters require a separate safety review |
| P2 · Binding compatibility | Locked Rust projection, [WinMD](winmd.md) rows for CLI calls, independent caller per free function and source checks for method families | `windows` only. No `windows-sys` ABI equivalence claim |
| P3 · Types | T1–T4 models, status, mask and handle methods. [Proof job](../.github/workflows/proofs.yml) checks 25 caller goals and 46 model lemmas | Resource predicates require explicit permissions and history. No proof of Windows itself |
| P4 · Source evidence | [486 declaration locations](sal.md) across 40 SDK headers, including 143 detailed parameter records. [ReactOS cases](reactos.md) plus [24 status mappings](extended-foundation.md) inform review | No automatic promotion of a candidate into a trusted specification |
| P5 · Executable properties | 73 CLI functions, 55 Automation conversions and 985 flag types have contract-derived runtime tests. The CLI counts active guards and shrinks failures | Open logic bodies compile for supported inputs and observations. Unbounded quantifiers outside the checked UTF-8 relation, raw pointers and resource histories remain proof-only |
| P6 · Scale and CI | [Conformance jobs](../.github/workflows/windows.yml) use two Windows Server x64 images. Separate builds bound the memory needed for the flag and handle catalogs | No desktop, ARM64 or older release guarantee. Building every feature at once is memory intensive |
| P7 · Distribution | [Git dependency](../specs/README.md), standalone client, lockfiles, packaging and examples | Registry publication, `xtask` and TFE submission remain on hold |

## Initial priorities

| Area | Implemented | Open |
| --- | --- | --- |
| Foundation and arithmetic | [Error translation, release conventions, SID sizes, modules and resources](extended-foundation.md). `MulDiv` scaling, unique nearest rounding with ties away from zero in the portable range | Last-error history, all status codes, asymmetric minimum integer cases and platform-specific overflow behavior |
| Text and globalization | [Encoding, IDN, normalization, comparison, locale and formatting](extended-text.md). Exact counted UTF-8 conversions and output observations, locale names and ICU classifiers, digits, case and mirrors | Full Unicode tables, arbitrary code pages, linguistic equivalence and exact contents on all inputs |
| Time and geometry | [Clocks, calendar, format and zone APIs](extended-time.md). [Half-open rectangles, intersection, bounding union, offsets, inflation, GDI modes and regions](extended-geometry.md) | DST transition histories, wall clock monotonicity, rasterized results and UI lifetimes |
| Memory | [Heap, local/global blocks, virtual memory and mappings](extended-resources.md), plus [heap growth, locks and mapped-view lifetimes](extended-io.md) | Allocation permissions, aliasing and deallocation state across real sequences |
| Storage and files | [Metadata, file opens, path buffers, enumeration](extended-resources.md), [volumes, pipes, console and completion ports](extended-io.md). Native directory counts and first NUL, sharing and [cancellation histories](resource-models.md) | File contents, transfer counts through raw output pointers, native asynchronous fixtures |
| Threading | Processor counts and groups, [IDs, priorities, events, mutexes, semaphores, timers and wait results](extended-resources.md) and [ownership transitions](synchronization.md) | Scheduling, fairness and lifetime protocols across threads |
| Network | Four exact byte-order functions, interface-index projection, [socket creation and transfers](extended-com-network.md), [readiness, address conversion, lookup and HTTP helpers](extended-internet.md) | Live network and protocol state, asynchronous transfer lifetimes and service-dependent responses |
| COM | [Apartment initialization results and OLE conversions](extended-com-network.md), [object identity, credits and apartment depth](resource-models.md) and COM flag groups | Apartment balancing across callbacks, precise interface ownership, structured storage and union payloads |

External contracts constrain observations on valid calls. They do not make
unsafe operations safe. Some allow zero or an error on every input. Some
classify only the ASCII subset or a small set of status codes. Independent
attachment checks establish that Creusot imports the stated clauses.
Solver success establishes caller properties under those assumptions.
Windows samples can refute a claim on a particular build.

## How to verify a change

1. Run the [local commands](../README.md#run-locally). Compare the pinned
   [SDK](sal.md) and [ReactOS](reactos.md) evidence locally when updating inputs.
   Follow the [refresh sequence](../README.md#how-the-generator-decides-what-to-test) after changing a
   specification or adapter. CI regenerates the decisions and compares both
   tables with the committed files without rewriting them.
2. On Windows run `python scripts/test-flags.py`, the [Automation test](extended-com-network.md)
   and the [VM campaign](../README.md#run-on-a-windows-vm). The CLI requires
   10,000 calls per function per host and an active observation for every postcondition.
   Each Automation function and flag type receives 512 generated cases.
3. On Linux run `bash scripts/check-consumer.sh`, `bash scripts/check-scale.sh`,
   `python3 scripts/check-external.py --consumer`, `python3 scripts/check-flags-consumer.py`
   and `python3 scripts/check-handles.py --consumer` with the pinned translator.
   Then run `bash scripts/prove.sh` with Why3find and the provers.
4. Check release erasure with `bash scripts/check-erasure.sh` and MinGW binutils.
   Verify the distributable package with
   `cargo package --locked -p windows-creusot --target x86_64-pc-windows-gnu --features all-contracts,all-models,flags-foundation,all-winrt-helpers,flags-runtime-storage,flags-wdk,handles-wdk`.

## Recorded campaigns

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
4. Run `python3 scripts/check-external.py --consumer` to verify every
   imported clause in generated independent callers. Test the selected
   feature alone and with the other domains. Refresh the inventories and
   review the generated changes to both ledgers.

A future `cargo xtask` could put inventory, candidate extraction and
drift checks behind one developer command. The current checks run directly
and independently. No application build depends on the maintenance tools.
