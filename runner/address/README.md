# In-memory WinSock scenarios

```console
python runner/address/run.py --plan runs/address-plan.json
python runner/address/run.py --check
python runner/address/run.py --native --output runs/address.json
```

The plan selects 36 dedicated WinSock functions. The portable check compares the scenario names with the captured IDs and exercises the bounded string decoders with valid, unterminated and mismatched buffers. Windows execution emits `scenario` observations only after all checks pass.

* Byte-order tests enumerate every 16-bit input and three 32-bit constructions for each value.
* Ethernet and IP tests compare narrow and wide text, check termination and parse the text back into local storage. The extended forms cover ports 1, 443 and 65535. Rust's address parser provides an independent check.
* The provider tests use the numeric documentation address 192.0.2.1 and numeric ports. No socket is created. There are no host name lookups, network communications or host information queries.
* A successful WinSock startup is paired with cleanup. Two owned manual-reset events are signalled and reset locally. Every [wait](https://learn.microsoft.com/en-us/windows/win32/api/winsock2/nf-winsock2-wsawaitformultipleevents) has a zero timeout. The fixture closes both events before cleanup.

These are independent assertions for specific inputs. They exercise the actual `windows` bindings and leave socket-specific behavior outside the scope of this suite.
