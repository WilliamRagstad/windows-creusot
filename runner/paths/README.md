# Owned file and path scenarios

Run `python runner/paths/run.py --native --output paths.json` on Windows.
The plan covers 29 dedicated APIs. Use `--plan plan.json` to enumerate
them and `--check` to run portable boundary and trace mutation tests.

Python creates a temporary root and supplies child-process temporary
directory variables. Rust creates a fresh subdirectory, opens a single
`TEST.DAT` with `CREATE_NEW`, writes four known bytes and checks file
metadata, name queries and reopening. The exact-name search stays inside
the fixture. The tests also check the default data stream and file name
of this owned file. They require a local file system supporting those
queries, as on the Windows CI images. They never enumerate drives or
change volume settings.

Handles close through their API-specific function, including cleanup on
unwinding. The suite checks that the reopened file remains usable after
closing the original handle. The Python context removes the root after
the child exits, including when a check fails. The output contains
`scenario` evidence with API IDs and counts. No local paths appear in
the report.

[FindFirstChangeNotificationW](https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-findfirstchangenotificationw)
requires a full directory path. Both notification calls use the fixture's
absolute name and disable recursive monitoring.
[FindFirstStreamW](https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-findfirststreamw)
and [FindFirstFileNameW](https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-findfirstfilenamew)
return search handles that require `FindClose`.
