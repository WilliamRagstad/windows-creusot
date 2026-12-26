# User-mode WDK runtime scenarios

This package exercises the 57 dedicated `Rtl*` entries in `Wdk::Storage::FileSystem` and `Wdk::System::SystemServices`. Their bindings in `windows` 0.101.0 import `ntdll.dll`. The executable runs in a regular Windows process. It loads no driver and changes no system object or access rights.

```console
python runner/wdk/run.py --plan runs/wdk-plan.json
python runner/wdk/run.py --check
python runner/wdk/run.py --native --output runs/wdk.json
```

The portable check compares the scenario names and 24 status translations with the dedicated contract capture and runs tests of the independent reference functions. The Windows command calls the bindings and checks returned values and effects before publishing the report. The resulting evidence has kind `scenario` because these assertions are handwritten. The exceptions are `RtlRandom` and `RtlRandomEx`, recorded as `domain` after native calls exceeded the former signed bound. The runner prints these counterexamples with both seed values. The ICU package separately compiles the Pearlite predicates it exercises.

The bitmap fixtures use [RtlInitializeBitMap](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/nf-wdm-rtlinitializebitmap) and check every nonempty subrange of eight 64-bit patterns. They compare the full set of clear runs, verify returned intervals and check which bits actually changed. Other cases cover bit positions, population counts, epoch offsets, status translations, memory comparisons, counted strings, GUID and numeric round trips, and signed error statuses.

SID buffers cover the header and up to fifteen subauthorities. [RtlInitializeSid](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/nf-ntifs-rtlinitializesid) sets the count, then the fixture fills the slots independently. ACLs and absolute security descriptors exist only in process-owned storage. Dedicated owners release allocated SIDs and Unicode strings. Initialization and cleanup helpers are excluded from the observed counts.

A missing binding, failed setup, mismatched result or incomplete set of observations fails the run. The report applies to the inputs exercised in that process. It does not establish a general theorem about all possible states or validate code running at kernel IRQLs.
