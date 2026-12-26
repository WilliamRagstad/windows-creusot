"""Reviewed WDK caller domains and selected observations, see docs/projection-wdk.md."""
import re

from projection_inputs import LINK, args, call_arguments

# Aligned access to whole C objects in this profile. In particular this list
# excludes packed event records, byte arrays, executable addresses and opaque
# contexts. The actual Rust *pointee* supplies the target-specific alignment.
OBJECTS = set("""
ACCESS_STATE ACL BASE_MCB BOOTDISK_INFORMATION BOOTDISK_INFORMATION_LITE
CACHE_MANAGER_CALLBACKS CACHE_UNINITIALIZE_EVENT CC_ASYNC_READ_CONTEXT
CC_ERROR_CALLBACK_CONTEXT CC_FILE_SIZES CLFS_MGMT_CLIENT_REGISTRATION
CLFS_MGMT_POLICY CLIENT_ID CLS_INFORMATION CLS_LSN CLS_SCAN_CONTEXT
CM_RESOURCE_LIST CONTROLLER_OBJECT COUNTED_REASON_CONTEXT CO_ADDRESS_FAMILY
CO_CALL_PARAMETERS CO_SAP CREATE_DISK DEVICE_DESCRIPTION DEVICE_OBJECT DEVPROPKEY
DEVPROPTYPE DISK_SIGNATURE DMA_IOMMU_INTERFACE DMA_IOMMU_INTERFACE_EX DRIVER_OBJECT
ECP_HEADER ECP_LIST ERESOURCE EX_RUNDOWN_REF FAST_MUTEX FILETIME FILE_LOCK
FILE_FS_SECTOR_SIZE_INFORMATION FILE_NETWORK_OPEN_INFORMATION FILE_OBJECT
FLT_CALLBACK_DATA FLT_CALLBACK_DATA_QUEUE FLT_FILE_NAME_INFORMATION FLT_NAME_CONTROL
FLT_REGISTRATION FLT_RELATED_CONTEXTS FLT_RELATED_CONTEXTS_EX FLT_RELATED_OBJECTS
FLT_VOLUME_PROPERTIES FSRTL_ADVANCED_FCB_HEADER FSRTL_PER_FILEOBJECT_CONTEXT
FSRTL_PER_FILE_CONTEXT FSRTL_PER_STREAM_CONTEXT FS_FILTER_CALLBACKS GUID HANDLE
IO_CONNECT_INTERRUPT_PARAMETERS IO_CREATE_STREAM_FILE_OPTIONS IO_CSQ IO_CSQ_IRP_CONTEXT
IO_DISCONNECT_INTERRUPT_PARAMETERS IO_DRIVER_CREATE_CONTEXT IO_PRIORITY_INFO
IO_REMOVE_LOCK IO_RESOURCE_REQUIREMENTS_LIST IO_STACK_LOCATION IO_STATUS_BLOCK IRP
KAPC_STATE KBUGCHECK_CALLBACK_RECORD KBUGCHECK_REASON_CALLBACK_RECORD
KDEVICE_QUEUE KDEVICE_QUEUE_ENTRY KDPC KDPC_WATCHDOG_INFORMATION KEVENT
KLOCK_QUEUE_HANDLE KMUTANT KQUEUE KSEMAPHORE KTIMER LARGE_MCB LINK_SHARE_ACCESS
LIST_ENTRY LUID MCB MDL NDIS_CALL_MANAGER_CHARACTERISTICS NDIS_CONFIGURATION_PARAMETER
NDIS_DMA_DESCRIPTION NDIS_EVENT NDIS_MINIPORT_TIMER NDIS_RW_LOCK NDIS_TIMER
NTSTATUS OBJECT_ATTRIBUTES ORHKEY PCALLBACK_OBJECT PEPROCESS PETHREAD
PFLT_CONTEXT PFLT_FILTER PFLT_INSTANCE PFLT_PORT PFLT_VOLUME PKINTERRUPT POHANDLE
PRIVILEGE_SET PROCESSOR_NUMBER PSECURITY_DESCRIPTOR PWSTR REGHANDLE
RTL_BITMAP RTL_HEAP_PARAMETERS SECTION_OBJECT_POINTERS SECURITY_CLIENT_CONTEXT
SECURITY_QUALITY_OF_SERVICE SECURITY_SUBJECT_CONTEXT SHARE_ACCESS STRING
TOKEN_GROUPS TOKEN_PRIVILEGES TUNNEL UNICODE_PREFIX_TABLE UNICODE_PREFIX_TABLE_ENTRY
UNICODE_STRING VPB WAIT_CONTEXT_BLOCK WORK_QUEUE_ITEM XSTATE_SAVE ZONE_HEADER
i32 u32 i64 u64 isize usize u16
""".split())

# These typed references designate the actual objects in the listed API
# families. Option<T> is always handled separately. No global rule that
# projected raw pointers or non-Option parameters must be non-null.
REQUIRED = {
    "ERESOURCE": ("Ex",),
    "FAST_MUTEX": ("Ex", "Ke"),
    "RTL_BITMAP": ("Rtl",),
    "KDEVICE_QUEUE": ("Ke",),
    "KDEVICE_QUEUE_ENTRY": ("Ke",),
    "KLOCK_QUEUE_HANDLE": ("Ke",),
    "KDPC": ("KeInitializeDpc", "KeInsertQueueDpc", "KeRemoveQueueDpc", "KeSetTargetProcessorDpc"),
    "KTIMER": ("Ke",),
    "KEVENT": ("Ke",),
    "KQUEUE": ("Ke",),
    "KMUTANT": ("Ke",),
    "KSEMAPHORE": ("Ke",),
    "FILE_LOCK": ("FsRtl",),
    "BASE_MCB": ("FsRtl",),
    "LARGE_MCB": ("FsRtl",),
    "MCB": ("FsRtl",),
    "FLT_CALLBACK_DATA_QUEUE": ("FltCbdq",),
    "NDIS_TIMER": ("Ndis",),
    "NDIS_EVENT": ("Ndis",),
    "NDIS_RW_LOCK": ("Ndis",),
    "NDIS_MINIPORT_TIMER": ("NdisM",),
}
# Only canonical FALSE and TRUE inputs, never infer a binary output from u8.
BOOLEAN = set("""
abandoned accessgranted allocate allocatedestinationstring allowmultiplecallbacks
allowrawmount alreadysynchronized asynchronous bcblistheld bsuccess cached
cacheenabled cancel cancelable caseinsensitive chargequota combinenames copyonopen
create deferredstartio delayclose disableallprivileges disablereadahead
disablewritebehind dma32bitaddresses dmaoperation effectiveonly enable
enableharderrors enableparallelflush engaged exclusive exclusivelock
failimmediately fforce fixerrors floatingsave fwrite generateonclose ignorebuffer
ignorecase includechilddevices initialowner initialstate internaldeviceiocontrol
invokeoncancel invokeonerror invokeonsuccess isdirectoryobject istargetinfomarshaled
keybyshortname leadingbackslashpermissible mailslotssupported memoryallocated
noncancelable objectcreated objectcreation openasself overrideconflict
pathnamepermissible pinaccess prefetching readoperation remote remotesession
remove resettodefault resourceassigned restart restartscan retrying
returnrecognizedpartitions returnsingleentry secondarybuffer selfsynchronized
serverisremote setoperation sharevector subjectcontextlocked synchronizewithmounts
update wait waitifactive wakehint watchtree wildcardspermissible
writethrough writetodevice zero
""".split())
NDIS_HANDLES = set("""
configurationhandle filehandle loghandle miniportadapterhandle miniportdmahandle
miniporthandle ndisadapterhandle ndisafhandle ndisbindinghandle ndisminiporthandle
ndispartyhandle ndisprotocolhandle ndissaphandle ndisvchandle protocolhandle
""".split())
# NTSTATUS values can be caller-chosen exit codes or forwarded device results.
# Only apply reserved-bit output checks to named status producers.
LOCAL_STATUS = set("""
RtlGenerateClass5Guid RtlInitUTF8StringEx RtlUTF8StringToUnicodeString
RtlUnicodeStringToInt64 RtlDescribeChunk RtlInitializeSidEx
RtlOemStringToCountedUnicodeString RtlReserveChunk
FltAllocateContext FltAllocateCallbackData FltAllocateCallbackDataEx
FltGetFileContext FltGetInstanceContext FltGetSectionContext FltGetStreamContext
FltGetStreamHandleContext FltGetTransactionContext FltGetVolumeContext
FltSetFileContext FltSetInstanceContext FltSetStreamContext FltSetStreamHandleContext
FltSetTransactionContext FltSetVolumeContext FltRegisterFilter FltStartFiltering
""".split())
PROVIDERS = {"ntoskrnl.exe", "ntdll.dll", "clfs.sys", "hal.dll", "fltmgr.sys",
             "ndis.sys", "pshed.dll", "offreg.dll", "ksecdd.sys", "vhfum.dll"}
POINTER = re.compile(r"\*(?:const|mut) (.+)")


def status_bits(name):
    # Biasing by 2^31 leaves bit 28 unchanged and avoids signed remainder.
    return f"(({name}.0@ + 2147483648) / 268435456) % 2 == 0"


def pointer_clause(fn, arg, ty):
    optional = ty.startswith("Option<")
    raw = ty[7:-1] if optional else ty
    ptr = POINTER.fullmatch(raw)
    if not ptr:
        return None
    leaf = ptr[1].split("::")[-1]
    slot = bool(POINTER.fullmatch(ptr[1]))
    if not slot and leaf not in OBJECTS:
        return None
    if optional:
        return f"match {arg} {{ None => true, Some(p) => p.is_aligned_logic() }}"
    if not slot and fn.startswith(REQUIRED.get(leaf, ())):
        return f"!{arg}.is_null_logic() && {arg}.is_aligned_logic()"
    return f"{arg}.is_aligned_logic()"


def clauses(signature, body):
    """Match the public declaration, single native link and direct argument use."""
    link = LINK.search(body)
    if not link or body.count("windows_core::link!") != 1:
        return [], []
    dll, fn, native = link.groups()
    if dll.lower() not in PROVIDERS or not re.match(rf"unsafe fn {fn}[<(]", signature):
        return [], []
    public = dict(args(signature.partition("(")[2].partition(")")[0]))
    abi = args(native)
    call = body[link.end():].partition(fn + "(")
    if not call[1]:
        return [], []
    actual = call_arguments(call[2])
    if len(abi) != len(actual):
        return [], []
    pre, post = [], []
    direct = {}
    for (name, native_ty), expression in zip(abi, actual):
        ty = public.get(name)
        if not ty or name == "result" or name.startswith("r#"):
            continue
        direct_arg = expression in (name, name + " as _")
        optional_arg = expression in (name + ".unwrap_or(core::mem::zeroed())",
                                      name + ".unwrap_or(core::mem::zeroed()) as _")
        if not ((direct_arg and ty == native_ty) or
                (optional_arg and ty == f"Option<{native_ty}>")):
            continue
        direct[name] = ty
        ptr = pointer_clause(fn, name, ty)
        if ptr:
            pre.append(ptr)
        elif fn == "IoAllocateMdl" and name == "chargequota" and ty == "u8":
            pre.append("chargequota@ == 0")
        elif ty == "u8" and (name in BOOLEAN or (fn == "KeInitializeEvent" and name == "state")):
            pre.append(f"{name}@ <= 1")
        elif ty == "i8" and name in {"accessmode", "previousmode", "waitmode"}:
            pre.append(f"{name}@ == 0 || {name}@ == 1")
        elif ty == "i8" and name == "stacksize" and fn.startswith("Io"):
            pre.append(f"{name}@ > 0")
        elif ty == "u8" and name in {"irql", "oldirql", "synchronizeirql"}:
            pre.append(f"{name}@ <= 31")
        elif ty.endswith("::NTSTATUS") and not ty.startswith("*") and name in {
                "iostatus", "propstatus", "dismountstatus", "operationstatus", "flusherror"}:
            pre.append(status_bits(name))
        elif dll == "ndis.sys" and name in NDIS_HANDLES and ty == "*const core::ffi::c_void":
            pre.append(f"!{name}.is_null_logic()")
        elif dll == "offreg.dll" and ty == "ORHKEY":
            pre.append(f"!{name}.0.is_null_logic()")
        elif dll == "fltmgr.sys":
            if ty in {"PFLT_FILTER", "PFLT_VOLUME", "PFLT_INSTANCE"}:
                pre.append(f"{name}.0@ != 0")
            elif ty == "FLT_SET_CONTEXT_OPERATION":
                pre.append(f"{name}.0@ == 0 || {name}.0@ == 1")
            elif ty == "PFLT_CONTEXT" and name == "newcontext":
                pre.append("!newcontext.0.is_null_logic()")

    if fn == "IoAllocateMdl" and direct.get("secondarybuffer") == "u8":
        if direct.get("irp", "").startswith("Option<*mut "):
            pre.append("secondarybuffer@ != 0 ==> match irp { None => false, Some(p) => !p.is_null_logic() }")
    if fn == "RtlInitializeBitMap" and direct.get("sizeofbitmap") == "Option<u32>":
        if direct.get("bitmapbuffer") == "Option<*const u32>":
            pre.append("match sizeofbitmap { None => true, Some(n) => n@ == 0 || "
                       "match bitmapbuffer { None => false, Some(p) => !p.is_null_logic() && "
                       "p.addr_logic()@ + ((n@ + 31) / 32) * 4 <= usize::MAX@ + 1 } }")
    if fn == "ClfsLsnCreate" and direct.get("offblock") == direct.get("crecord") == "u32":
        pre.extend(["offblock@ % 512 == 0", "crecord@ < 512"])
    if dll == "fltmgr.sys" and fn == "FltAllocateContext" and direct.get("contextsize") == "usize":
        pre.append("0 < contextsize@ && contextsize@ <= 65535")
        if direct.get("contexttype") == "u16":
            pre.append(" || ".join(f"contexttype@ == {n}" for n in (1, 2, 4, 8, 16, 32, 64)))
    if dll == "fltmgr.sys" and fn == "FltCompareInstanceAltitudes" and signature.endswith(" -> i32"):
        if direct.get("instance1") == direct.get("instance2") == "PFLT_INSTANCE":
            post.append("instance1.0 == instance2.0 ==> result@ == 0")
    if dll == "ndis.sys" and fn == "NdisGetCurrentProcessorCpuUsage" and signature.endswith(" -> u32"):
        if abi == [("pcpuusage", "*mut u32")] and actual == ["&mut result__"]:
            post.append("result@ <= 100")
    if fn in LOCAL_STATUS and signature.endswith("::NTSTATUS") and "::NTSTATUS);" in link[0]:
        post.append(status_bits("result"))
        if fn.startswith("Flt"):
            for name in ("context", "returnedcontext", "retfilter", "retnewcallbackdata"):
                if direct.get(name, "").startswith("*mut "):
                    post.append(f"result.0@ == 0 ==> !{name}.is_null_logic()")
    return pre, post
