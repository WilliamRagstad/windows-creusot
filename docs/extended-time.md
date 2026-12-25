# Time, calendars and formatting

Enable `proof-time` to import the 24 external specifications listed below
with the [value models](value-models.md). These are assumptions for Creusot
callers. They do not execute Win32 calls, change timer resolution or read a
machine's clock during the test campaign.

| Family | Functions | What callers may infer |
| --- | ---: | --- |
| [System clock](../specs/src/windows/Win32/System/SystemInformation/system.rs) | 4 | UTC and local calendar fields, clock ranges, upper bound on the two system-clock `FILETIME` samples |
| [Time zones](../specs/src/windows/Win32/System/Time/zones.rs) | 2 | The standard and dynamic queries return 0, 1, 2 or the invalid sentinel |
| [Performance](../specs/src/windows/Win32/System/Performance/performance.rs) and [auxiliary](../specs/src/windows/Win32/System/WindowsProgramming/auxiliary.rs) counters | 3 | Both performance queries succeed with valid storage on supported systems. A successful auxiliary query supplies a positive frequency |
| [WinMM timers](../specs/src/windows/Win32/Media/multimedia.rs) | 2 | The two period calls return the success or unsupported-resolution code |
| [Formatting](../specs/src/windows/Win32/Globalization/date_formats.rs) | 8 | Date and time A/W/Ex and duration/Ex use signed 32-bit slice counts. A positive capacity bounds the returned length |
| [Calendar data](../specs/src/windows/Win32/Globalization/calendar.rs) | 3 | A/W/Ex distinguish string requests from numeric output. A successful numeric request returns four ANSI or two UTF-16 units |
| [ICU](../specs/src/windows/Win32/Globalization/icu.rs) | 2 | Calendar equivalence is reflexive for a live object. Date formatting fields 0 through 16 map to the corresponding calendar fields |

## Assumptions and limits

- The system has a representable Gregorian clock. Both
  [UTC](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemtime)
  and [local time](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getlocaltime)
  follow the [SYSTEMTIME](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ns-minwinbase-systemtime)
  field ranges. The clock contracts
  include second 60 for processes with [leap-second support](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/ns-processthreadsapi-process_leap_second_info).
  Prove `wSecond < 60` before using `ordinary_clock`. The two system
  `FILETIME` functions assume samples within the
  [conversion domain](https://learn.microsoft.com/en-us/windows/win32/api/timezoneapi/nf-timezoneapi-filetimetosystemtime).
  There is no ordering between separate reads.
- Unsafety remains with the caller. Supply live, correctly sized and aligned
  storage, writable outputs, readable inputs, valid locale and format strings,
  and the required null values for reserved parameters. The non-null checks
  do not prove these obligations. See the [standard](https://learn.microsoft.com/en-us/windows/win32/api/timezoneapi/nf-timezoneapi-gettimezoneinformation)
  and [dynamic](https://learn.microsoft.com/en-us/windows/win32/api/timezoneapi/nf-timezoneapi-getdynamictimezoneinformation)
  time zone status codes. Output pointer contents, transition rules
  and time zone conversion across daylight saving changes remain open.
- The [performance counter](https://learn.microsoft.com/en-us/windows/win32/api/profileapi/nf-profileapi-queryperformancecounter)
  and [frequency](https://learn.microsoft.com/en-us/windows/win32/api/profileapi/nf-profileapi-queryperformancefrequency)
  guarantees assume Windows XP or later. An [auxiliary counter](https://learn.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-queryauxiliarycounterfrequency)
  may be unavailable. The positive-frequency assumption applies only on success.
- Pair every successful [timeBeginPeriod](https://learn.microsoft.com/en-us/windows/win32/api/timeapi/nf-timeapi-timebeginperiod)
  request with [timeEndPeriod](https://learn.microsoft.com/en-us/windows/win32/api/timeapi/nf-timeapi-timeendperiod)
  using the same period. The return contracts cannot track this history.
- Use `None` to request the buffer size. A sizing call can report more than
  the supplied capacity. The contracts permit failure and leave the
  actual formatted characters unconstrained. See
  [date](https://learn.microsoft.com/en-us/windows/win32/api/datetimeapi/nf-datetimeapi-getdateformatex),
  [time](https://learn.microsoft.com/en-us/windows/win32/api/datetimeapi/nf-datetimeapi-gettimeformatex),
  [duration](https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-getdurationformatex)
  and [calendar](https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-getcalendarinfoa)
  return conventions.
- The [ICU date field](https://unicode-org.github.io/icu-docs/apidoc/released/icu4c/udat_8h.html)
  mapping uses the named field values in the pinned projection and was
  cross-checked against ICU 76. The [calendar comparison](https://unicode-org.github.io/icu-docs/apidoc/released/icu4c/ucal_8h.html)
  assumes the calendar objects remain stable for the call.
