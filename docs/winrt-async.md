# WinRT asynchronous histories

The [projection inventory](windows-inventory.md) identifies 2,441 WinRT
members returning a projected asynchronous operation or action. The
[`winrt-async-models` feature](../specs/src/models/winrt_async.rs)
provides one client protocol for all four shapes sharing
[IAsyncInfo][info]. An operation uses its result observation as `T`.
An action uses `()`. The two progress variants enable progress reports.
The protocol contributes **zero additional method contracts** to that
inventory. A caller must establish the history for a particular producer.

## What must be established

The caller assigns a fresh nonnegative instance number to one lifetime,
ties each IAsyncInfo reference to that same underlying object and serializes
observations at the relevant decision points. A numeric Id alone cannot
establish identity. Both [ready][ready] and [spawned][spawn] operations
in the pinned Rust implementation can return 1. Preserve the instance
number through aliases. Never reuse it for a new lifetime.

The model records immutable observations. A returned buffer needs a link
to its [backing identity and revision](streams.md) before the client can
reason about its contents. A successful initiating call yields a Launch
whose initial state may already be terminal. An initiating error yields
no launch. This is separate from failure of an operation that did start.

| Event | Required prior evidence | Effect |
| --- | --- | --- |
| RequestCancel | Running | Latch the [request][cancel]. Completion can still win the race |
| Progress | Running and progress enabled | Increment only the observation count. No monotonic payload assumption |
| Settle | Running | Exactly one transition to success with a value, cancellation or failure with a negative HRESULT |
| Register | No previous handler | Bind one nonnegative handler token, including on an already completed operation |
| Notify | Terminal, matching token and matching [status][status] | Mark the single delivery. Registration may still be returning to its caller |
| Take | Success, matching value and unconsumed result | Consume the result once across aliases |
| Status, Id, ErrorCode | Correct observation on a live object | Preserve all state. ErrorCode is modeled only in the failure branch |
| Close | Terminal and any registered callback delivered | Permanently end client access through every alias |

The Completed setter can call a late handler [synchronously][callback].
Register denotes its assignment point. Notify can immediately follow it
before the setter returns. A callback already queued by a provider needs
its own ordering evidence. The client discipline waits for delivery before
closing and retrieves the result at most once. These stronger client rules
allow [one-shot producers][once] and respect the documented [close rule][close].
They do not require a provider to reject every misuse or to make progress.

A history contains exactly one more snapshot than events. Every adjacent
pair must agree with the corresponding step and instance. Failed getters
are separate from operation failure. For example, an error while querying
ErrorCode does not reveal the underlying HRESULT. A failed setter with
unknown effects ends the usable history until the caller can establish a
new observation. Cancellation has no assumed numeric HRESULT.

## Checks

The [external client](../tests/consumer/src/winrt_async.rs) constructs a
cancel-then-success witness. Separate obligations reject double extraction,
duplicate callbacks, reading a successful value after failure and splicing
a different lifetime into a history. The model also checks terminal outcome
stability and exclusion of calls after close.

Run these from the workspace with the Creusot 0.16 toolchain. Coma
translation checks the model and consumer. Run the normal proof jobs
with Why3find to discharge the obligations.

```sh
cargo +nightly-2026-10-26 creusot --only coma -p windows-creusot -- --locked --target x86_64-pc-windows-gnu --features winrt-async-models
(cd tests/consumer && cargo +nightly-2026-10-26 creusot --only coma -- --locked --target x86_64-pc-windows-gnu --features async-history)
```

On Windows the [local fixture](../scripts/winrt_values.py) in
`python scripts/winrt_values.py --native` uses windows-future 0.101.0.
It checks immediate delivery, duplicate-handler rejection, one-shot
retrieval, propagated failure and a controlled race. A channel holds
the worker until Cancel returns, then releases it to finish successfully.
The test uses timeouts. Its results describe those Rust providers only.

[info]: https://learn.microsoft.com/en-us/uwp/api/windows.foundation.iasyncinfo
[status]: https://learn.microsoft.com/en-us/uwp/api/windows.foundation.asyncstatus
[cancel]: https://learn.microsoft.com/en-us/windows/win32/api/asyncinfo/nf-asyncinfo-iasyncinfo-cancel
[callback]: https://learn.microsoft.com/en-us/uwp/api/windows.foundation.iasyncoperation-1.completed
[close]: https://learn.microsoft.com/en-us/uwp/api/windows.foundation.iasyncinfo.close
[ready]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/future/src/async_ready.rs
[spawn]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/future/src/async_spawn.rs
[once]: https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/future/src/async.rs
