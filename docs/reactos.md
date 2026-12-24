# ReactOS evidence

The [advisory index](../metadata/reactos.json) records selected case facts
and source locations from [ReactOS at the pinned revision](https://github.com/reactos/reactos/tree/2f40c31e5e7cbee91ebfa69e0c4394455198c664/modules/rostests).
It includes ReactOS API tests and a Wine test carried in the same tree.
These are expectations in source code. No ReactOS tests were executed to
produce the index. Neither the verifier nor the property runner reads it.

## Interpret the evidence

| Binding | Evidence | Review boundary |
| --- | --- | --- |
| `MultiByteToWideChar` | Four direct strict UTF-8 conversion cases | Two input bytes, including a terminating zero. Null query, adequate capacity, short buffer and invalid encoding |
| `LCIDToLocaleName` | A related default-locale conversion in Wine tests | Uses a resolved locale ID instead of the Rust contract's numeric sentinel. The test includes a ReactOS x64 skip |
| `MulDiv` | Reference calculation in coordinate mapping | The mapping comparison tolerates an error of one. No independent arithmetic assertion |
| `htons`, `ntohs` | Setup and a composed service port check | A service lookup sits between conversions. No isolated byte-order oracle |
| `htonl`, `ntohl` | Loopback conversion in test setup | No assertion about a conversion result |

For the conversion rows, capacity zero means a null-destination query.
The error field `0xBEAF` is a test sentinel and provides no general
last-error guarantee on success. The test harness selects rows by encoded
major and minor versions and uses `0xA00` for ReactOS. These values are
independent of Windows build numbers. Inspect the linked harness lines
before drawing conclusions. A [SAL annotation](sal.md) and a passing test
can both inform review without establishing a universal postcondition.

## Reproduce offline

Check the committed index against the reviewed entries, with no external
checkout or network access.

```sh
python3 scripts/reactos-evidence.py --check
python3 -B -m unittest discover -s scripts -p 'test_reactos_evidence.py'
```

To additionally validate the upstream sources, use a local ReactOS checkout
at commit `2f40c31e5e7cbee91ebfa69e0c4394455198c664`.

```sh
python3 scripts/reactos-evidence.py --checkout /path/to/reactos --check
```

The [script](../scripts/reactos-evidence.py) validates six LF-normalized
SHA-256 digests, extracts the four selected conversion rows, and verifies
that each other reviewed range contains the relevant call. The contextual
notes are manually curated. To change the pin, review the actual test
harness, hashes, ranges and interpretations together. Omit `--check`
with `--checkout` to regenerate the JSON. No third-party test source
needs to be committed.
