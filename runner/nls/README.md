# Native NLS scenarios

Run `python runner/nls/run.py --native --output nls.json` on Windows.
The standalone package exercises 44 dedicated Win32 globalization APIs.
`--plan plan.json` lists the expected IDs and `--check` runs portable
negative controls. Only the native mode can produce observations.

The runner uses decimal strings and a leap-day timestamp with an explicit
en-US locale, and disables user overrides for number and currency formats.
It does not change any regional setting. The default geographic name is
checked only for bounds and termination on success. Its contents stay
inside the process.

The checks compare ordinal searches against Rust slice windows and strict
UTF-8 conversion against Rust's UTF-8 bytes. Cases include malformed UTF-16,
embedded zeros, overlapping matches and supplementary characters. Output
slices are bracketed by guard elements. The tests distinguish explicit
lengths, counts including a terminator, numeric calendar outputs and the
byte bound for [GetGeoInfoEx](https://learn.microsoft.com/windows/win32/api/winnls/nf-winnls-getgeoinfoex).
Each counted API call occurs through the real binding. The independent
assertions are classified as `scenario` evidence.

[GetDurationFormatEx](https://learn.microsoft.com/windows/win32/api/winnls/nf-winnls-getdurationformatex)
documents the duration patterns. [GetStringScripts](https://learn.microsoft.com/windows/win32/api/winnls/nf-winnls-getstringscripts)
documents the delimited script names. The dedicated ICU suite runs separately.
