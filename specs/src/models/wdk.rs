//! WDK value relations and client-owned observations. Pointer facts and
//! snapshots alone never confer permission to access kernel memory.
use creusot_std::{prelude::*, std::ptr::PointerExt};
use windows::Win32::Foundation::{HANDLE, NTSTATUS};

/// Prefix sums count every bit in the pointer-width word, including its high bit.
#[logic(open)]
pub fn population(word: usize, count: u32) -> bool {
    pearlite! {
        exists<totals: Seq<Int>>
            totals.len() == usize::BITS@ + 1 && totals[0] == 0
            && totals[usize::BITS@] == count@
            && (forall<i: Int> 0 <= i && i < usize::BITS@ ==>
                totals[i + 1] == totals[i] + (word@ / i.pow2()) % 2)
    }
}

#[logic(open)]
pub fn ascii_key(value: u16, fold: bool) -> Int {
    pearlite! {
        if fold && 97 <= value@ && value@ <= 122 { value@ - 32 } else { value@ }
    }
}

/// Lexicographic order on counted code units. Invoke with fold only when
/// both inputs are ASCII. U+0000 does not terminate either slice.
#[logic(open)]
pub fn precedes(a: Seq<u16>, b: Seq<u16>, fold: bool) -> bool {
    pearlite! {
        exists<i: Int> 0 <= i && i <= a.len() && i < b.len()
            && (forall<j: Int> 0 <= j && j < i ==>
                ascii_key(a[j], fold) == ascii_key(b[j], fold))
            && (i == a.len() || (i < a.len() && ascii_key(a[i], fold) < ascii_key(b[i], fold)))
    }
}

/// One stable RTL_BITMAP revision. Keep a client-supplied allocation identity
/// because a recycled pointer can designate a different bitmap later.
pub struct Bitmap {
    pub allocation: Int,
    pub revision: Int,
    pub bits: Seq<bool>,
}

#[cfg(feature = "wdk-services")]
#[logic(open)]
pub fn bitmap_view(
    image: Bitmap,
    header: windows::Wdk::System::SystemServices::RTL_BITMAP,
    permission: &creusot_std::ghost::Perm<*const [u32]>,
) -> bool {
    use creusot_std::std::ptr::SlicePointerExt;
    pearlite! {
        image.allocation >= 0 && image.revision >= 0 && image.bits.len() == header.SizeOfBitMap@
        && !header.Buffer.is_null_logic() && header.Buffer.addr_logic()@ % 4 == 0
        && header.Buffer as *const u32 == (*permission.ward()).thin()
        && image.bits.len() <= 32 * permission.val_unsized()@.len()
        && (forall<i: Int> 0 <= i && i < image.bits.len() ==>
            image.bits[i] == ((permission.val_unsized()@[i / 32]@ / (i % 32).pow2()) % 2 == 1))
    }
}

#[logic(open)]
pub fn run(image: Bitmap, first: Int, length: Int, value: bool) -> bool {
    pearlite! {
        0 <= first && 0 < length && first + length <= image.bits.len()
        && (forall<i: Int> first <= i && i < first + length ==> image.bits[i] == value)
    }
}

/// A synchronized search for a positive-length run. The hint affects cost
/// and selection. There is no assumption about a lowest returned index.
#[logic(open)]
pub fn found(image: Bitmap, length: u32, value: bool, index: u32) -> bool {
    pearlite! {
        image.allocation >= 0 && image.revision >= 0 && image.bits.len() <= u32::MAX@
        && length@ > 0
        && if index == u32::MAX {
            !(exists<i: Int> run(image, i, length@, value))
        } else {
            run(image, index@, length@, value)
        }
    }
}

/// RtlFindClearBitsAndSet (value=false) or RtlFindSetBitsAndClear (true).
/// The caller supplies both observations under one uninterrupted lock.
#[logic(open)]
pub fn find_and_flip(before: Bitmap, length: u32, value: bool, index: u32, after: Bitmap) -> bool {
    pearlite! {
        found(before, length, value, index)
        && if index == u32::MAX {
            before == after
        } else {
            after.allocation == before.allocation && after.revision == before.revision + 1
            && after.bits.len() == before.bits.len()
            && (forall<i: Int> 0 <= i && i < after.bits.len() ==>
                after.bits[i] == (if index@ <= i && i < index@ + length@ {
                    !value
                } else { before.bits[i] }))
        }
    }
}

/// Applies only to the fwpuclnt.dll imports. The Rust NTSTATUS wrapper
/// reinterprets a DWORD. Preserve low Win32 errors as well as high-bit
/// failure codes (WFP, RPC, HRESULT). Only zero denotes success.
#[logic(open)]
pub fn management_result(status: NTSTATUS) -> bool {
    pearlite! { status.0@ < 0 || (0 <= status.0@ && status.0@ <= u16::MAX@) }
}

#[logic(open)]
pub fn session_token(handle: HANDLE) -> bool {
    pearlite! { !handle.0.is_null_logic() && handle.0.addr_logic() != usize::MAX }
}

/// Engine generation distinguishes sessions even if the native handle is reused.
/// The client establishes both freshness and the binding to an open engine.
pub struct Session {
    pub handle: HANDLE,
    pub generation: Int,
    pub open: bool,
}

/// Snapshot of a successfully created enumeration, frozen at creation.
/// T is the object type. Version changes require a fresh snapshot.
pub struct Enumeration<T> {
    pub session: Session,
    pub handle: HANDLE,
    pub generation: Int,
    pub objects: Seq<T>,
    pub offset: Int,
    pub live: bool,
}

#[logic(open)]
pub fn enumerating<T>(session: Session, e: Enumeration<T>) -> bool {
    pearlite! {
        session.open && session.generation >= 0 && session_token(session.handle)
        && session == e.session && e.generation >= 0 && e.live && session_token(e.handle)
        && 0 <= e.offset && e.offset <= e.objects.len()
    }
}

#[logic(open)]
pub fn created<T>(session: Session, handle: HANDLE, outcome: NTSTATUS, e: Enumeration<T>) -> bool {
    pearlite! {
        outcome.0@ == 0 && enumerating(session, e) && e.handle == handle && e.offset == 0
    }
}

/// Correlate a successful Enum call with the returned page. A short page
/// exhausts the enumerator. No cursor position is inferred on failure.
#[logic(open)]
pub fn page<T>(
    session: Session,
    before: Enumeration<T>,
    requested: u32,
    outcome: NTSTATUS,
    returned: u32,
    entries: Seq<T>,
    after: Enumeration<T>,
) -> bool {
    pearlite! {
        outcome.0@ == 0 && enumerating(session, before) && enumerating(session, after)
        && after.handle == before.handle && after.generation == before.generation
        && after.objects == before.objects && after.offset == before.offset + returned@
        && entries.len() == returned@ && returned@ <= requested@
        && (returned@ < requested@ ==> after.offset == before.objects.len())
        && entries == before.objects.subsequence(before.offset, after.offset)
    }
}

#[logic(open)]
pub fn destroyed<T>(
    session: Session,
    before: Enumeration<T>,
    outcome: NTSTATUS,
    after: Enumeration<T>,
) -> bool {
    pearlite! {
        outcome.0@ == 0 && enumerating(session, before) && !after.live
        && after.handle == before.handle && after.generation == before.generation
        && after.session == session && after.objects == before.objects && after.offset == before.offset
    }
}

/// One native allocation, even for an array of pointers or a descriptor
/// with several interior aliases. A caller supplies the original outer address.
pub struct OwnedResult {
    pub outer: *mut core::ffi::c_void,
    pub generation: Int,
    pub live: bool,
}

/// A successful FwpmFreeMemory0 observation retires the entire allocation.
/// Inner views do not own a free. No post-call pointer value is assumed.
#[logic(open)]
pub fn freed(before: OwnedResult, argument: *mut core::ffi::c_void, after: OwnedResult) -> bool {
    pearlite! {
        before.live && before.generation >= 0 && !argument.is_null_logic() && before.outer == argument
        && !after.live
        && after.outer == before.outer && after.generation == before.generation
    }
}

/// The optional argument is lowered with zero as the default. A valid
/// destination descriptor can still lack enough capacity for the digits.
#[logic(open)]
pub fn formatted_integer(base: Option<u32>, status: NTSTATUS) -> bool {
    pearlite! {
        let supported = match base {
            None => true,
            Some(b) => b@ == 0 || b@ == 2 || b@ == 8 || b@ == 10 || b@ == 16,
        };
        if supported {
            status == windows::Win32::Foundation::STATUS_SUCCESS
                || status == windows::Win32::Foundation::STATUS_BUFFER_OVERFLOW
        } else {
            status == windows::Win32::Foundation::STATUS_INVALID_PARAMETER
        }
    }
}

/// A probe with zero length does not imply a writable byte. A nonzero
/// length requires a representable address range and a separate write permit.
#[logic(open)]
pub fn output_extent(buffer: Option<*mut core::ffi::c_void>, length: u32) -> bool {
    pearlite! {
        length@ == 0 || match buffer {
            None => false,
            Some(p) => !p.is_null_logic() && p.addr_logic()@ + length@ <= usize::MAX@ + 1,
        }
    }
}

#[logic(open)]
pub fn wait_status(status: NTSTATUS, timed: bool) -> bool {
    pearlite! {
        status.0@ <= 0 || status == windows::Win32::Foundation::STATUS_ABANDONED
        || status == windows::Win32::Foundation::STATUS_USER_APC
        || status == windows::Win32::Foundation::STATUS_ALERTED
        || (timed && status == windows::Win32::Foundation::STATUS_TIMEOUT)
    }
}

/// A reported size query is useful only for the same key revision and
/// information class. The byte count on overflow is the required size,
/// not a license to read the entire output buffer.
pub struct KeyRecord {
    pub key: HANDLE,
    pub generation: Int,
    pub revision: Int,
    pub information_class: Int,
    pub bytes: Seq<u8>,
}

#[logic(open)]
pub fn key_query(
    record: KeyRecord,
    handle: HANDLE,
    class: Int,
    capacity: u32,
    outcome: NTSTATUS,
    reported: u32,
    initialized: Seq<u8>,
) -> bool {
    pearlite! {
        session_token(handle) && record.key == handle && record.generation >= 0
        && record.revision >= 0 && record.information_class == class
        && record.bytes.len() > 0 && reported@ == record.bytes.len()
        && if outcome.0@ == 0 {
            reported@ <= capacity@ && initialized == record.bytes
        } else {
            capacity@ < reported@
            && ((outcome == windows::Win32::Foundation::STATUS_BUFFER_TOO_SMALL
                    && initialized.len() == 0)
                || (outcome == windows::Win32::Foundation::STATUS_BUFFER_OVERFLOW
                    && initialized.len() <= capacity@
                    && initialized == record.bytes.subsequence(0, initialized.len())))
        }
    }
}

/// A section handle may be closed while its mapped view remains. The
/// mapping's identity belongs to an address space and a fresh generation.
pub struct SectionView {
    pub address_space: Int,
    pub generation: Int,
    pub base: Int,
    pub size: Int,
    pub live: bool,
}

#[logic(open)]
pub fn mapped(view: SectionView, address: Int) -> bool {
    pearlite! {
        view.live && view.generation >= 0 && view.address_space >= 0
        && 0 <= view.base && view.base <= address && address < view.base + view.size
        && view.base + view.size <= usize::MAX@ + 1
    }
}

#[logic(open)]
pub fn unmapped(
    before: SectionView,
    process: Int,
    address: Int,
    status: NTSTATUS,
    after: SectionView,
) -> bool {
    pearlite! {
        status.0@ == 0 && before.address_space == process && mapped(before, address)
        && !after.live && after.address_space == process && after.generation == before.generation
        && after.size == before.size && after.base == before.base
    }
}

/// Bind a report to the counted bytes supplied by the source driver. This
/// does not establish that the descriptor accepts the report identifier.
#[cfg(feature = "wdk-native")]
#[logic(open)]
pub fn report(
    packet: windows::Wdk::Devices::HumanInterfaceDevice::HID_XFER_PACKET,
    data: &creusot_std::ghost::Perm<*const [u8]>,
    expected_id: u8,
    expected: Seq<u8>,
) -> bool {
    use creusot_std::std::ptr::SlicePointerExt;
    pearlite! {
        packet.reportId == expected_id && packet.reportBufferLen@ == expected.len()
        && !packet.reportBuffer.is_null_logic() && packet.reportBuffer as *const u8 == (*data.ward()).thin()
        && expected.len() <= data.val_unsized()@.len()
        && expected == data.val_unsized()@.subsequence(0, expected.len())
    }
}

/// Storage for one well-formed revision-one SID. The identifier authority
/// is big-endian and each subauthority is a little-endian DWORD.
#[cfg(feature = "wdk-files")]
#[logic(open)]
pub fn sid_view(
    sid: windows::Win32::Security::PSID,
    data: &creusot_std::ghost::Perm<*const [u8]>,
    authority: Int,
    subauthorities: Seq<u32>,
) -> bool {
    use creusot_std::std::ptr::SlicePointerExt;
    pearlite! {
        let bytes = data.val_unsized()@;
        !sid.0.is_null_logic() && sid.0 as *const u8 == (*data.ward()).thin()
        && subauthorities.len() <= 15 && 8 + 4 * subauthorities.len() <= bytes.len()
        && bytes[0]@ == 1 && bytes[1]@ == subauthorities.len()
        && 0 <= authority && authority < 281474976710656
        && (forall<i: Int> 0 <= i && i < 6 ==>
            bytes[2 + i]@ == (authority / (8 * (5 - i)).pow2()) % 256)
        && (forall<i: Int, j: Int> 0 <= i && i < subauthorities.len() && 0 <= j && j < 4 ==>
            bytes[8 + 4 * i + j]@ == (subauthorities[i]@ / (8 * j).pow2()) % 256)
    }
}

#[logic(open)]
#[requires(unmapped(before, process, address, status, after))]
#[ensures(!mapped(after, any_address))]
pub fn revoke_entire_view(
    before: SectionView,
    process: Int,
    address: Int,
    status: NTSTATUS,
    after: SectionView,
    any_address: Int,
) {
}

#[logic(open)]
#[requires(destroyed(session, before, status, after))]
#[ensures(!enumerating(session, after))]
pub fn no_page_after_destroy<T>(
    session: Session,
    before: Enumeration<T>,
    status: NTSTATUS,
    after: Enumeration<T>,
) {
}

#[logic(open)]
#[requires(find_and_flip(before, n, value, u32::MAX, after))]
#[ensures(before == after)]
pub fn failed_search_preserves_bitmap(before: Bitmap, n: u32, value: bool, after: Bitmap) {}

#[logic(open)]
#[requires(wait_status(status, false))]
#[ensures(status != windows::Win32::Foundation::STATUS_TIMEOUT)]
pub fn untimed_wait_cannot_time_out(status: NTSTATUS) {}

/// A timeout can be reported only if an actual timeout pointer was passed.
/// Some(null) and None have the same Windows ABI representation.
#[cfg(feature = "wdk-kernel")]
#[logic(open)]
pub fn wait_outcome(count: Int, any: bool, timeout: Option<*const i64>, status: NTSTATUS) -> bool {
    pearlite! {
        let timed = match timeout { None => false, Some(t) => !t.is_null_logic() };
        status.0@ == 0
            || (any && 0 < status.0@ && status.0@ < count)
            || (128 <= status.0@ && status.0@ < 128 + count)
            || status == windows::Win32::Foundation::STATUS_ALERTED
            || status == windows::Win32::Foundation::STATUS_USER_APC
            || (timed && status == windows::Win32::Foundation::STATUS_TIMEOUT)
    }
}

/// Conventional PCI configuration space. Unused PCI_SLOT_NUMBER bits must
/// be zero. The low five bits encode the device and the next three the function.
#[cfg(feature = "wdk-kernel")]
#[logic(open)]
pub fn pci_transfer(
    kind: windows::Wdk::System::SystemServices::BUS_DATA_TYPE,
    slot: u32,
    address: usize,
    offset: u32,
    length: u32,
) -> bool {
    pearlite! {
        kind.0@ == 4 && slot@ < 256 && address@ != 0 && length@ > 0
        && offset@ + length@ <= 256 && address@ + length@ - 1 <= usize::MAX@
    }
}

/// A snapshot of a counted string, bound to the backing allocation by a
/// caller-supplied permission. Length and capacity are bytes, not elements.
#[cfg(feature = "wdk-kernel")]
#[logic(open)]
pub fn unicode_content(
    header: windows::Win32::Foundation::UNICODE_STRING,
    permission: &creusot_std::ghost::Perm<*const [u16]>,
    content: Seq<u16>,
) -> bool {
    use creusot_std::std::ptr::SlicePointerExt;
    pearlite! {
        header.Length@ <= header.MaximumLength@ && header.Length@ == 2 * content.len()
        && header.MaximumLength@ <= 2 * permission.val_unsized()@.len()
        && header.Buffer.0 as *const u16 == (*permission.ward()).thin()
        && content == permission.val_unsized()@.subsequence(0, content.len())
    }
}

/// An append copies only counted code units. A short buffer preserves
/// the original contents and its Length, even when the source has embedded NULs.
#[cfg(feature = "wdk-kernel")]
#[logic(open)]
pub fn unicode_append(
    before: Seq<u16>,
    extra: Seq<u16>,
    capacity_bytes: u16,
    status: NTSTATUS,
    after: Seq<u16>,
) -> bool {
    pearlite! {
        2 * before.len() <= capacity_bytes@ && 2 * extra.len() <= u16::MAX@
        && if 2 * (before.len() + extra.len()) > capacity_bytes@ {
            status == windows::Win32::Foundation::STATUS_BUFFER_TOO_SMALL && after == before
        } else {
            status.0@ == 0 && after.len() == before.len() + extra.len()
            && after.subsequence(0, before.len()) == before
            && after.subsequence(before.len(), after.len()) == extra
        }
    }
}
