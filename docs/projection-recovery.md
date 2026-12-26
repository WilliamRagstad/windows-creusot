# Nonvolatile memory and System Restore

`scripts/projection_recovery.py` matches all ten free functions in the locked
[NonVolatile] and [Restore] bindings. Each rule checks the feature, full
signature, DLL, calling convention, native declaration and forwarding body.
Changing how the range slice becomes a pointer and a count disables its rule.

## Nonvolatile memory

The 64-bit declarations in [winnt.h] specify the byte counts, pointer roles,
flag bits and default token. The caller profile uses non-null buffers with
mathematically representable byte ranges, including every element of
[FlushRanges]. The token output slot for [Get] is aligned, eight bytes wide
and separate from the buffer. [Free] excludes the all-ones default token,
which [Drain] and [Flush] can use. [Write] requires the disjoint buffers of
[RtlCopyMemory]. Neither byte buffer needs word alignment.

| Operation | Flags in the caller profile |
| --- | --- |
| [Flush] and [FlushRanges] | 0 for normal operation or 1 for deferred drain |
| [Fill] | 1 for flush, 2 for non-temporal fill, 3 for persistence, 257 for flush with deferred drain |
| [Write] | 0 for ordinary copy or the same four modes as fill |

The older [Write] page describes the flags as reserved. The pinned SDK
explicitly defines the write flags. Use zero for the older interface.
The profile excludes redundant combinations with ignored bits. The contracts
do not assert durability, mapped-file ownership, byte contents, valid token
provenance or a completed drain.

These seven APIs expose `DWORD` through the SDK and `u32` through windows-rs.
Their documented DDI return tables describe NTSTATUS values. The rules use
the unsigned [status bit patterns] for success and invalid parameter.
[Get] also permits access denied and information length mismatch. This is
a contract for the published return tables, without a claim that every OS
version or undocumented error path has been tested.

## System Restore

[SRSetRestorePointA] and [SRSetRestorePointW] take a packed input record
and a separate status record. Input sizes are 16 bytes plus 64 single-byte
or 256 two-byte description elements. The status has a four-byte code and
an eight-byte sequence number. The rules check disjoint, non-null,
representable ranges. They leave the status contents and Boolean result
unconstrained. Even success may reuse an earlier restore point.

[SRRemoveRestorePoint] accepts a sequence number. This caller profile
excludes the zero initialization value from Microsoft's [creation example].
It does not assert that Windows rejects zero or that a positive number
identifies a live restore point. The documented allowance for internal
errors rules out a closed two-value result set.

Run `python3 scripts/test_projection_recovery.py` for offline tests. Set
`WINDOWS_RECOVERY_SRC` to the locked crate's `src/Windows` directory to
also check every real wrapper, generator routing and platform gating.

[NonVolatile]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/System/Memory/NonVolatile/mod.rs
[Restore]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/System/Restore/mod.rs
[status bit patterns]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32/Foundation/mod.rs
[winnt.h]: https://github.com/microsoft/win32metadata/blob/d6d7983138d82991cdaf76f855dc0ab3b70bb8a5/generation/WinSDK/RecompiledIdlHeaders/um/winnt.h#L24545-L24724
[Get]: https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntddk/nf-ntddk-rtlgetnonvolatiletoken
[Free]: https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntddk/nf-ntddk-rtlfreenonvolatiletoken
[Drain]: https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntddk/nf-ntddk-rtldrainnonvolatileflush
[Flush]: https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntddk/nf-ntddk-rtlflushnonvolatilememory
[FlushRanges]: https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntddk/nf-ntddk-rtlflushnonvolatilememoryranges
[Fill]: https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntddk/nf-ntddk-rtlfillnonvolatilememory
[Write]: https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntddk/nf-ntddk-rtlwritenonvolatilememory
[RtlCopyMemory]: https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/nf-wdm-rtlcopymemory
[SRSetRestorePointA]: https://learn.microsoft.com/en-us/windows/win32/api/srrestoreptapi/nf-srrestoreptapi-srsetrestorepointa
[SRSetRestorePointW]: https://learn.microsoft.com/en-us/windows/win32/api/srrestoreptapi/nf-srrestoreptapi-srsetrestorepointw
[SRRemoveRestorePoint]: https://learn.microsoft.com/en-us/windows/win32/api/srrestoreptapi/nf-srrestoreptapi-srremoverestorepoint
[creation example]: https://learn.microsoft.com/en-us/windows/win32/sr/using-system-restore
