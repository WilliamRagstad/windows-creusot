# In-memory WinRT streams

Enable `winrt-stream-models` for
[`windows_creusot::models::streams`](../specs/src/models/streams.rs).
The relations apply to a concrete
[`Buffer` and `DataReader`](https://github.com/microsoft/windows-rs/blob/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Storage/Streams/mod.rs#L1-L250)
on one client timeline. They compile only in a Windows Creusot build.
An ordinary call to a WinRT method supplies no hidden tracking or automatic
proof of ownership.

## One image per backing object

Keep a fresh instance number per object lifetime and share it across
all known aliases. An `Alias<Buffer>` pairs a concrete reference with
that identity. `Image` holds the current revision, visible length and
one optional value per byte of capacity. The client must establish the
alias relation and use only the current revision. Two references to one
buffer can observe the same mutation even when both Rust receivers use
`&self`.

| Evidence | Relation | Consequence |
| --- | --- | --- |
| [Creation](https://learn.microsoft.com/en-us/uwp/api/windows.storage.streams.buffer.-ctor) followed by a confirmed empty length | `empty` | Fresh revision and no credited bytes |
| Successful [capacity](https://learn.microsoft.com/en-us/uwp/api/windows.storage.streams.buffer.capacity) and [length](https://learn.microsoft.com/en-us/uwp/api/windows.storage.streams.buffer.length) reads on a stable revision | `observed` | Length fits capacity |
| Exclusive length update | `set_length` | Success gives the requested length and unchanged capacity. Retain knowledge only in the common prefix |
| Verified write into a visible subrange | `wrote` | Record the exact bytes and preserve all other entries |
| Successful [IBufferByteAccess](https://learn.microsoft.com/en-us/windows/win32/api/robuffer/nf-robuffer-ibufferbyteaccess-buffer) and a permission for the initialized prefix | `permitted_prefix` | Check pointer provenance, length and every byte against the image |

Here `None` in a byte slot means unknown. Growing the length grants no
credit for newly visible bytes, even after shrinking and growing again.
Retaining the common prefix requires a concrete length-only update with
no other writes. The client supplies actual exclusive access during
mutation. A successful pointer query alone never creates a Creusot
`Perm`. Keep the allocation alive, bind the pointer to this object and
revision and establish the initialized slice by a valid borrow.

## Reading a stable prefix

[FromBuffer](https://learn.microsoft.com/en-us/uwp/api/windows.storage.streams.datareader.frombuffer)
starts at offset zero. Establish every byte of the visible prefix and freeze
all source aliases while the reader can access the storage. The model
requires neither a deep copy nor shared implementation storage. Serialize
operations on the reader and keep one current cursor across its aliases.

For example, consider capacity four and length two. After writing
`[0x41, 0x00]`, a reader starts with two unconsumed bytes. A successful
[ReadByte](https://learn.microsoft.com/en-us/uwp/api/windows.storage.streams.datareader.readbyte)
yields `0x41` and leaves one. A successful one-byte
[ReadBytes](https://learn.microsoft.com/en-us/uwp/api/windows.storage.streams.datareader.readbytes)
fills the destination with `0x00` and leaves zero. A third successful
single-byte read violates the relation. The remaining count can be
checked through a second alias with
[UnconsumedBufferLength](https://learn.microsoft.com/en-us/uwp/api/windows.storage.streams.datareader.unconsumedbufferlength).
The array length must fit `u32` before entering the projected call.

`set_length`, `read_byte` and `read_bytes` take the projected Rust
`Result`. On error, pass `None` for the next snapshot. Re-establish
state independently before using it again. A failed operation gives
no rollback guarantee and does not release outstanding borrows.
Successful [Close](https://learn.microsoft.com/en-us/uwp/api/windows.storage.streams.datareader.close)
retires the cursor for all aliases. This model excludes asynchronous
loading, detaching, external mutation and custom `IBuffer` implementations.

The five proof goals check alias visibility, the capacity ceiling,
initialization on growth, exact one-byte consumption and exclusion of
a successful read past the end. They reason from the supplied relations.
No WinRT activation is required or tested by these goals.
