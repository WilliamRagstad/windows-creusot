# System call profiles

## Policy observations

[CeipIsOptedIn](https://learn.microsoft.com/windows/win32/api/windowsceip/nf-windowsceip-ceipisoptedin)
combines consent with the machine's ability to send data. The logic symbol
`fixed_ceip_environment()` describes a caller assumption that both facts
have fixed values throughout the modeled execution. Given `Some((c, a))`,
a nonzero result is equivalent to `c && a`. This is a proposition about
Win32 truth. A nonzero value can differ from one. The
[consumer proof](../tests/consumer/src/lib.rs) uses that equivalence.

The default proof context supplies no policy evidence. If the policy,
network conditions or user can change between calls, leave the observation
unknown. With `None` there is no constraint on the result. The model
neither queries a real policy nor performs telemetry.

## Releasing a Simple MAPI allocation

[MAPIFreeBuffer](https://learn.microsoft.com/windows/win32/api/mapi/nf-mapi-mapifreebuffer)
selects an owned, non-null, live root allocation from Simple MAPI.
A return of `SUCCESS_SUCCESS` confirms release. `MAPI_E_FAILURE` reports
failure. The caller must track provenance, aliases and consumption of the
release right. The pointer restriction alone cannot do this. Extended MAPI
providers and arbitrary heap addresses are outside this model.

## Input record profiles

The two [MSCHAP](https://learn.microsoft.com/windows/win32/api/mschapp/nf-mschapp-mschapsrvchangepassword)
[entry points](https://learn.microsoft.com/windows/win32/api/mschapp/nf-mschapp-mschapsrvchangepassword2)
use a caller profile with canonical Boolean flags and aligned, non-null
record addresses. The first call can omit the old LM record when its
presence flag is false. The second profile supplies all four records.
These are verification-only input checks. They do not model credential
contents, authorization, account state or success. No test makes these calls.
