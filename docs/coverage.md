# Roadmap and Windows coverage

This ledger tracks the `windows`-only milestone. The supported combination
is the Microsoft Rust projection **0.101.0** and Creusot **0.16.0**.
Use the [feature guide](../README.md#use-from-another-crate) to select a
subset. The default feature set is empty.

## What the counts mean

| Unit | Count | Evidence |
| --- | ---: | --- |
| Native Win32 free functions | 7 | [Signatures](../metadata/bindings.json), [clauses](../metadata/clauses.json), Windows calls and downstream callers |
| Rust status methods | 7 | [Extern specs](../specs/src/models/value.rs) and independent client proofs |
| Rust flag methods | 1,074 | [179 projected types](../metadata/flags.json) × six operations, source checks, downstream postconditions and generated tests |
| T1–T4 logical definitions | 73 | [47 value definitions](value-models.md) and [26 resource definitions](resource-models.md) |
| Model lemmas | 8 | Four value and four resource goals sent to Why3find |
| Synthetic functions | 1,000 | [25 namespaces](scale.md) for collision and capacity testing only |

There are **1,088 external function and method specifications**. Only
seven call a native Win32 entry point. The 35 value types, 14 resource
types and 179 flag types cover 227 distinct binding types.
`MULTI_BYTE_TO_WIDE_CHAR_FLAGS` participates in two families.

## Phase acceptance

| Phase | Acceptance check | Scope and remaining work |
| --- | --- | --- |
| P0 · Direct calls | [Independent workspace](../tests/consumer) imports the specs, checks the original bindings and fails when the import or dependency is removed. [Release comparison](../scripts/check-erasure.sh) requires identical machine code and relocations | Windows x64 GNU objects. Runtime and proof tools stay separate. Other architectures and MSVC code comparisons remain open |
| P1 · Structure | Namespace files use a dotted helper that expands to native `extern_spec!`. The same declarations feed the test compiler. CI checks fully qualified IDs, signatures and duplicate short names | Domain features are additive. No automatic discovery from scanning `lib.rs` |
| P2 · Binding compatibility | Git client, pinned Rust sources and native WinMD rows agree on the selected APIs. A changed package, path, feature or signature fails review | Only `windows`. Raw `windows-sys` projects different types and is explicitly deferred |
| P3 · Types | T1–T4 definitions, eight lemmas, seven status methods and the flag families. [Proof job](../.github/workflows/proofs.yml) checks client and model goals | Resource relations require a caller-supplied history or permission. No blanket validity or ownership invariant |
| P4 · Source evidence | [WinMD](winmd.md), [SDK SAL](sal.md) and [ReactOS](reactos.md) use pinned inputs. Candidates have traceable sources and review limits | Selected declarations and cases. General annotation mining, automatic promotion and an `xtask` are deferred |
| P5 · Executable properties | Generated native calls use reviewed adapters. Preconditions select inputs. Postconditions produce monitors, guard counts and shrunk failures. [Flag tests](flags-consumer.md) observe updates | Executable Pearlite subset. No runtime interpretation of permissions, quantifiers or arbitrary history |
| P6 · Scale and CI | [Conformance jobs](../.github/workflows/windows.yml) cover two Windows builds. Source drift, report completeness, sharding, synthetic collisions and 1,074 real method imports are checked | Sharding uses whole native paths. Server x64 only. No desktop, ARM64 or older Windows guarantee |
| P7 · Distribution | [Git dependency](../specs/README.md), standalone client, lockfiles, crate packaging, compatibility rules and examples | Git distribution. Registry publication and TFE submission are on hold |

## Initial priorities

| Area | Implemented | Left for a later review |
| --- | --- | --- |
| Foundation and status | `BOOL`, `VARIANT_BOOL`, `HRESULT`, `NTSTATUS`, `WIN32_ERROR`, IDs, geometry, property keys, message words | API-specific failure sentinels, last-error state and richer return projections |
| Arithmetic and time | `MulDiv` zero divisor, zero multiplier and bounded identity cases. Calendar, clock, time-zone and `FILETIME` models | Full rounding and overflow specification, time-zone transitions and clock-dependent native tests |
| Text and globalization | `MultiByteToWideChar` for strict UTF-8. `LCIDToLocaleName` for the user default. Counted buffers, terminators and UTF-16 predicates | Exact output contents, success criteria, more encodings and `WideCharToMultiByte` |
| Networking | Exact `htons`, `ntohs`, `htonl`, `ntohl` contracts. `SOCKET` histories, shutdown directions and `WSABUF` bounds | Real socket creation, I/O, cancellation and shutdown sequences |
| Storage, memory and threading | File bounds, memory snapshots, handle generations, process pairs and overlapped completion relations | Native allocation, handle acquisition, duplication and close, file and asynchronous I/O fixtures |
| Graphics, UI and security | Transparent flag operations plus value-level geometry | UI lifetimes, callbacks, message delivery and permission checks specific to each API |
| COM | Local reference credits and release relation | Interface-specific methods, apartment state and system-wide lifetime claims |

The two buffer contracts deliberately limit their permitted inputs.
They allow a zero result on failure. The runner could accept an implementation
that always returned zero for those two functions. `MulDiv` accepts all
triples, with guarantees only where a guard applies. These distinctions
matter when interpreting both a proof and a green Windows campaign.

## How to verify a change

1. Check the [binding inventory](bindings.md), [native snapshot](winmd.md)
   and [flag source schema](flags-consumer.md). Review upstream evidence
   before accepting a new assumption. The SDK and ReactOS checkout checks
   are reproducible locally. Default CI checks their recorded evidence.
2. Run `cargo test --locked --workspace --features flag-tests` on Windows
   and run the [VM campaign](../README.md#run-on-a-windows-vm). CI requires
   10,000 calls per native function per server, every postcondition active
   and the full frozen clause list. The flag driver samples 512 pairs per
   type. Method tests and native call counts are reported separately.
3. On Linux, run `bash scripts/check-consumer.sh`, `bash scripts/check-scale.sh`
   and `python3 scripts/check-flags-consumer.py` with the pinned translator.
   Translation checks metadata attachment. Run `bash scripts/prove.sh` with
   the complete verifier installation for deductive proofs.
4. Run `bash scripts/check-erasure.sh` with the Windows GNU target and MinGW
   binutils. The fixtures cover all seven native APIs and representative
   status and flag methods. This checks optimized object code, relocations
   and section sizes. It makes no promise about compile time or every program.
5. Check the isolated crate with
   `cargo package --locked -p windows-creusot --target x86_64-pc-windows-gnu --features all-contracts,all-models,all-flags`.
   Inspect the dependency tree and review any new build dependency.

An external specification is an assumption available to a caller.
A successful client proof establishes the caller's property under those
assumptions. A failing native test can disprove an assumption on that
Windows build. Passing samples cannot establish it for all executions.

## Baseline measurements

The [native and downstream run](https://github.com/WilliamRagstad/windows-creusot/actions/runs/51677281436)
for [a22562b](https://github.com/WilliamRagstad/windows-creusot/commit/a22562b09f5007678deb620d9bd3b6aee1b55bfd)
produced the following results with seed 42. The table covers that
workflow only. Consult the separate [proof history](https://github.com/WilliamRagstad/windows-creusot/actions/workflows/proofs.yml)
for solver results.

| x64 host | Win32 calls | Postconditions exercised | Disagreements | Flag tests passed |
| --- | ---: | ---: | ---: | ---: |
| Server 2022, 20348.6019 | 70,000 | 13/13 | 0 | 179/179 |
| Server 2025, 26100.34034 | 70,000 | 13/13 | 0 | 179/179 |

Both campaigns activated the three `MulDiv` guards 2,602, 2,452 and
2,439 times respectively. Equal seeds intentionally exercise the same
input sequence on the two OS versions. Running on both hosts checks OS compatibility with a shared input sample.

## Adding another domain

1. Locate the exact Rust item and compare its signature, safety requirements
   and return projection with the underlying WinMD entry. Keep the fully
   qualified Rust path as its identifier and record the binding version.
2. Add a feature in [the spec manifest](../specs/Cargo.toml) forwarding
   only the required upstream modules. Register a namespace file once in
   [the catalog](../specs/src/lib.rs). Write a dotted `win32_spec!` block
   or a native `extern_spec!` method declaration. Put reusable logical
   predicates in a proof-only model module.
3. For an executable declaration, inspect all permitted inputs and native
   side effects before adding a typed call adapter. State the expected
   behavior only in the contract. Unknown operations must fail generation.
   Keep stateful or proof-only operations outside the native runner until
   it can construct, observe and clean up their resources correctly.
4. Add an independent client, verify the imported clauses and test the
   selected feature alone and with the other domains. Update the reviewed
   evidence and this ledger after checking the diff.

A future `cargo xtask` could put inventory, candidate extraction and
drift checks behind one developer command. The current checks run directly
and independently. No application build depends on the maintenance tools.
