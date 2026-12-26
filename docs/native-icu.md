# Running the ICU contracts on Windows

Run these commands from the repository root with Python 3 and stable Rust. The final command requires a Windows machine with the ICU exports used by `windows` 0.101.0.

```console
python runner/icu/run.py --plan runs/icu-plan.json
python runner/icu/run.py --check
python runner/icu/run.py --native --output runs/icu.json
```

The plan lists API identities. The portable tests inject invalid inputs and wrong results into the predicate evaluator without invoking foreign functions. Only the native command calls Windows and produces observations. It deletes any previous report first and publishes the new file only after checking every result, coverage and report identity.

## What runs

The dedicated `proof-win32-icu` capture in `metadata/contracts.json` contains 93 declarations, 322 preconditions and 184 postconditions. The package build script parses their Rust signatures with Syn and their actual Pearlite clauses with `pearlite-syn`. A changed inventory or an unsupported operation stops the build. Regenerate and check the capture using the repository coverage checks whenever the specs change.

For each declaration the script emits a typed wrapper around the matching `windows::Win32::Globalization` function. It evaluates all preconditions before entering ICU and all postconditions on the actual return value. The wrapper records a call only after those checks succeed. The full run requires all 93 functions and a true antecedent for each of the 142 postcondition implications. On older Windows builds the Python launcher probes each required export in the corresponding system DLL before linking. If an import is missing, it excludes only affected wrappers and records each affected ID and export under `skipped`. The aggregate runner independently limits which skips it will accept for that OS build. Every available wrapper must be called and activate all its implication guards. Failures identify the API, numeric arguments and violated clause.

Integer views, enum fields, addresses and return values use checked `i128` arithmetic with Euclidean division and remainder. This suffices for the current 32-bit operands and pointer bounds, including one past `usize::MAX`. The checker reads addresses without dereferencing pointers. The only callback observation is presence. Generic string parameters use live `PCSTR` and `PCWSTR` witnesses.

The fixtures include the following cases.

* Every code point through U+10FFFF for direction, block and three binary properties, plus all admissible property selectors over ASCII and selected non-ASCII inputs.
* Every 16-bit value in each of three collation order constructions, including negative signed inputs.
* All 1,365 strings of up to five UTF-16 units drawn from NUL, A and a lead and trail surrogate. The fixtures include embedded NULs, unpaired surrogates, overlapping moves and disjoint copies.
* Terminated and counted conversions, length queries, malformed UTF-8 with substitution, a synchronous escape callback and spare guard words for output buffers.
* Live break iterators, Unicode sets, serialized sets, property maps and mutable and immutable code point tries. Owned objects are closed before COM teardown. The read-only property map is borrowed. Setup and cleanup calls do not increase the observed API count.

Microsoft describes the [Windows ICU libraries and COM requirements](https://learn.microsoft.com/en-us/windows/win32/intl/international-components-for-unicode--icu-). ICU documents [mutable trie ownership and conversion](https://unicode-org.github.io/icu-docs/apidoc/released/icu4c/umutablecptrie_8h.html).

## Interpreting a passing run

A pass establishes agreement for the sampled inputs, the installed Windows ICU and the captured predicates. A conditional guarantee may leave many results unconstrained. For example, the `u_strFromUTF8` postcondition accepts null or the destination pointer. Checking it cannot establish the correctness of decoded text. Guard words provide additional fixture checks. The contracts alone cannot prove allocation validity, buffer contents, resource ownership or correctness on untested OS versions.
