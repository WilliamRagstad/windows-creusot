# Running GDI+ contracts on Windows

The worker plans 591 of the 624 [dedicated GDI+ declarations](gdiplus-contracts.md).
There are 420 input clauses and 1,168 postconditions in that plan. The
[33 excluded declarations](../runner/gdiplus/unsupported.json) are grouped
by the fixture or wrapper they still need. Plan generation checks that the
two sets partition the ledger. A plan alone earns zero native observations.

Run from the repository root with Python 3 and stable Rust.

```sh
python runner/gdiplus/run.py --check --plan gdiplus-plan.json
python runner/gdiplus/run.py --native --output gdiplus-observations.json
```

The second command requires Windows. It builds a separate, locked Cargo
package against the same windows 0.101.0 bindings as the specifications.
It runs the executable in a fresh process. GDI+ requires a desktop Windows
environment with system fonts and the built-in PNG, JPEG and TIFF codecs.
The worker uses a memory DC and off-screen bitmaps. Files and streams
contain only images produced by that worker. The Python driver owns and
removes the temporary directory.

For a non-Windows compilation check, install the Rust
`x86_64-pc-windows-gnu` target and pass `--cross`. The portable `--check`
suite tests translation, malformed trace rejection and mutations. When
`rustc` is available, the suite also executes translated predicates over
boundary values, including an unterminated UTF-16 output and a scan line
that would cross address zero. Both modes leave the observation file alone.

## What runs

The driver reads each declaration in `specs/src/windows/Win32/Graphics/GdiPlus`
and compares its clauses with `metadata/contracts.json`. It generates a
Rust wrapper for every selected binding. The worker evaluates each
precondition before calling the real function. It uses the returned status
and observed mutable slices to evaluate the postconditions. Once per call
it also checks that the same predicate rejects synthetic statuses −1 and
22. Those two predicate evaluations never call Windows or increment counts.

This small translator maps Pearlite integer views to widened Rust integers,
logical null tests to raw pointer tests and slice snapshots to captured
lengths. It checks every row in the scan-line quantifier. This allows the
same source clauses to run against caller-owned storage with positive and
negative strides as well as a bitmap with GDI+ managed storage. It never
interprets a non-null result slot as proof that the returned pointer is
live. Constructors separately require success and a non-null object before
the fixture uses it.

Four deterministic scenarios exercise pixels at different coordinates,
matrix orders, colors, paths, brushes, clipping, region serialization, font
metrics, text, codecs and metafiles. They include independent checks of
PNG pixel round trips, a two-frame TIFF, singular matrix inversion, an
out-of-bounds pixel, exact path coordinates and terminated family names.
The metafile callback plays only the current record of a worker-created
drawing. Its lifetime ends with the synchronous enumeration. Objects are
disposed before shutdown. A failed assertion ends the isolated worker
without publishing a partial observation set.

## Reading the evidence

Each row identifies an API, counts actual calls and separately counts
zero-status successes. For example, an unavailable optional operation can
return a contract-permitted failure. Such a call exercises the status
predicate but cannot exercise a success-only implication's consequent.
The driver rejects an unplanned event, an out-of-domain status or a plan
entry with no event. Setup failures, missing codecs, a process crash and
assertion failures fail the job.

These measurements can reveal counterexamples for the exercised inputs.
They leave other inputs, resource histories, operating system versions
and rendering equivalence open. They do not prove universal validity.

## Native references

- [GDI+ startup and object lifetime](https://learn.microsoft.com/windows/win32/api/gdiplusinit/nf-gdiplusinit-gdiplusstartup)
- [Image functions and their corresponding flat API calls](https://learn.microsoft.com/windows/win32/gdiplus/-gdiplus-image-flat)
- [Metafile enumeration callback and record playback](https://learn.microsoft.com/windows/win32/api/gdiplustypes/nc-gdiplustypes-enumeratemetafileproc)
- [Path gradient operation unavailable in version 1.0](https://learn.microsoft.com/windows/win32/api/gdipluspath/nf-gdipluspath-pathgradientbrush-getgraphicspath)
