//! Private synchronization scenarios. Never create named objects, access
//! another process, change scheduling policy or pass borrowed callback data.
mod checks;
use checks::{available, distinct, semaphore};
use std::ffi::c_void;
use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;
use windows::core::{PCSTR, PCWSTR};

macro_rules! event {
    ($name:ident($($arg:expr),* $(,)?)) => {{
        let result = $name($($arg),*);
        println!("{}", stringify!($name));
        result
    }};
}

fn owned(value: windows::core::Result<HANDLE>) -> HANDLE {
    let h = value.unwrap();
    assert!(!h.is_invalid());
    h
}

unsafe fn inspect() {
    unsafe {
        let pid = event!(GetCurrentProcessId());
        let tid = event!(GetCurrentThreadId());
        assert_ne!(pid, 0);
        assert_ne!(tid, 0);
        assert_eq!(pid, std::process::id());
        let pseudo = event!(GetCurrentThread());
        assert!(!pseudo.0.is_null());
        assert_eq!(GetThreadId(pseudo), tid);
        let process = owned(event!(OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION,
            false,
            pid
        )));
        let thread = owned(event!(OpenThread(
            THREAD_QUERY_LIMITED_INFORMATION,
            false,
            tid
        )));
        assert_eq!(GetProcessId(process), pid);
        assert_eq!(GetThreadId(thread), tid);
        let class = event!(GetPriorityClass(process));
        assert!(
            [
                IDLE_PRIORITY_CLASS,
                NORMAL_PRIORITY_CLASS,
                HIGH_PRIORITY_CLASS,
                ABOVE_NORMAL_PRIORITY_CLASS,
                BELOW_NORMAL_PRIORITY_CLASS,
                REALTIME_PRIORITY_CLASS
            ]
            .iter()
            .any(|c| class == c.0)
        );
        for h in [thread, pseudo] {
            let priority = event!(GetThreadPriority(h));
            assert!((THREAD_PRIORITY_IDLE.0..=THREAD_PRIORITY_TIME_CRITICAL.0).contains(&priority));
        }
        // Console processes need not own a message queue.
        let idle = event!(WaitForInputIdle(process, 0));
        assert!([0, WAIT_TIMEOUT.0, WAIT_FAILED.0].contains(&idle));
        CloseHandle(thread).unwrap();
        CloseHandle(process).unwrap();

        let groups = event!(GetActiveProcessorGroupCount());
        let capacity = event!(GetMaximumProcessorGroupCount());
        assert!(groups > 0 && capacity >= groups);
        let active = event!(GetActiveProcessorCount(ALL_PROCESSOR_GROUPS));
        let maximum = event!(GetMaximumProcessorCount(ALL_PROCESSOR_GROUPS));
        assert!(active > 0 && maximum >= active);
        for group in 0..groups {
            let count = event!(GetActiveProcessorCount(group));
            let limit = event!(GetMaximumProcessorCount(group));
            available(count, limit);
        }
        assert!(event!(GetCurrentProcessorNumber()) < 64);
    }
}

unsafe fn signals() {
    unsafe {
        let manual = owned(event!(CreateEventA(None, true, true, PCSTR::null())));
        let automatic = owned(event!(CreateEventExA(
            None,
            PCSTR::null(),
            CREATE_EVENT_INITIAL_SET,
            EVENT_ALL_ACCESS.0
        )));
        let empty = owned(event!(CreateEventExW(
            None,
            PCWSTR::null(),
            CREATE_EVENT_MANUAL_RESET,
            EVENT_ALL_ACCESS.0
        )));
        let handles = [empty, automatic, manual];
        distinct(&handles.map(|h| h.0.addr()));
        assert_eq!(
            event!(WaitForMultipleObjects(&handles, true, 0)),
            WAIT_TIMEOUT
        );
        // Wait-all timeout must not consume the automatic event.
        assert_eq!(
            event!(WaitForMultipleObjects(&handles, false, 0)).0,
            WAIT_OBJECT_0.0 + 1
        );
        assert_eq!(
            event!(WaitForMultipleObjectsEx(&handles, false, 0, true)).0,
            WAIT_OBJECT_0.0 + 2
        );
        assert_eq!(
            event!(WaitForSingleObjectEx(automatic, 0, false)),
            WAIT_TIMEOUT
        );
        assert_eq!(
            event!(SignalObjectAndWait(empty, manual, 0, false)),
            WAIT_OBJECT_0
        );
        assert_eq!(
            event!(SignalObjectAndWait(automatic, empty, 0, true)),
            WAIT_OBJECT_0
        );
        assert_eq!(
            event!(WaitForMultipleObjectsEx(&handles, true, 0, false)),
            WAIT_OBJECT_0
        );
        assert_eq!(
            event!(WaitForSingleObjectEx(automatic, 0, true)),
            WAIT_TIMEOUT
        );
        for handle in handles {
            CloseHandle(handle).unwrap();
        }
        // Exercise both ends of the SDK cardinality bound and the largest
        // possible successful object index. Every handle is independently owned.
        let mut largest = Vec::new();
        for i in 0..64 {
            let flags = if i == 63 {
                CREATE_EVENT_MANUAL_RESET | CREATE_EVENT_INITIAL_SET
            } else {
                CREATE_EVENT_MANUAL_RESET
            };
            largest.push(owned(event!(CreateEventExA(
                None,
                PCSTR::null(),
                flags,
                EVENT_ALL_ACCESS.0
            ))));
        }
        distinct(&largest.iter().map(|h| h.0.addr()).collect::<Vec<_>>());
        assert_eq!(
            event!(WaitForMultipleObjects(&largest, false, 0)).0,
            WAIT_OBJECT_0.0 + 63
        );
        assert_eq!(
            event!(WaitForMultipleObjectsEx(&largest, true, 0, false)),
            WAIT_TIMEOUT
        );
        assert_eq!(
            event!(WaitForMultipleObjects(&largest[63..], true, 0)),
            WAIT_OBJECT_0
        );
        for h in largest {
            CloseHandle(h).unwrap();
        }
        assert_eq!(event!(SleepEx(0, false)), 0);
        assert_eq!(event!(SleepEx(0, true)), 0);

        for initial in [false, true] {
            let flags = if initial {
                CREATE_MUTEX_INITIAL_OWNER
            } else {
                0
            };
            for mutex in [
                owned(event!(CreateMutexA(None, initial, PCSTR::null()))),
                owned(event!(CreateMutexW(None, initial, PCWSTR::null()))),
                owned(event!(CreateMutexExA(
                    None,
                    PCSTR::null(),
                    flags,
                    MUTEX_ALL_ACCESS.0
                ))),
                owned(event!(CreateMutexExW(
                    None,
                    PCWSTR::null(),
                    flags,
                    MUTEX_ALL_ACCESS.0
                ))),
            ] {
                // Initial ownership adds one acquisition to recursion depth.
                for _ in 0..2 {
                    assert_eq!(
                        event!(WaitForSingleObjectEx(mutex, 0, false)),
                        WAIT_OBJECT_0
                    );
                }
                for _ in 0..(2 + i32::from(initial)) {
                    ReleaseMutex(mutex).unwrap();
                }
                assert!(ReleaseMutex(mutex).is_err());
                CloseHandle(mutex).unwrap();
            }
        }

        for initial in [0, 1, 3] {
            let maximum = 3;
            semaphore(initial, maximum);
            for sem in [
                owned(event!(CreateSemaphoreA(
                    None,
                    initial,
                    maximum,
                    PCSTR::null()
                ))),
                owned(event!(CreateSemaphoreW(
                    None,
                    initial,
                    maximum,
                    PCWSTR::null()
                ))),
                owned(event!(CreateSemaphoreExA(
                    None,
                    initial,
                    maximum,
                    PCSTR::null(),
                    None,
                    SEMAPHORE_ALL_ACCESS.0
                ))),
                owned(event!(CreateSemaphoreExW(
                    None,
                    initial,
                    maximum,
                    PCWSTR::null(),
                    Some(0),
                    SEMAPHORE_ALL_ACCESS.0
                ))),
            ] {
                for _ in 0..initial {
                    assert_eq!(event!(WaitForSingleObjectEx(sem, 0, false)), WAIT_OBJECT_0);
                }
                assert_eq!(event!(WaitForSingleObjectEx(sem, 0, false)), WAIT_TIMEOUT);
                let mut old = -1;
                ReleaseSemaphore(sem, maximum, Some(&mut old)).unwrap();
                assert_eq!(old, 0);
                assert!(ReleaseSemaphore(sem, 1, None).is_err());
                for _ in 0..maximum {
                    assert_eq!(event!(WaitForSingleObjectEx(sem, 0, false)), WAIT_OBJECT_0);
                }
                assert_eq!(event!(WaitForSingleObjectEx(sem, 0, false)), WAIT_TIMEOUT);
                CloseHandle(sem).unwrap();
            }
        }
        for (manual, timer) in [
            (
                false,
                owned(event!(CreateWaitableTimerW(None, false, PCWSTR::null()))),
            ),
            (
                true,
                owned(event!(CreateWaitableTimerExW(
                    None,
                    PCWSTR::null(),
                    CREATE_WAITABLE_TIMER_MANUAL_RESET,
                    TIMER_ALL_ACCESS.0
                ))),
            ),
        ] {
            assert_eq!(event!(WaitForSingleObjectEx(timer, 0, false)), WAIT_TIMEOUT);
            SetWaitableTimer(timer, &-10000, 0, None, None, false).unwrap();
            assert_eq!(
                event!(WaitForSingleObjectEx(timer, 15000, false)),
                WAIT_OBJECT_0
            );
            let expected = if manual { WAIT_OBJECT_0 } else { WAIT_TIMEOUT };
            assert_eq!(event!(WaitForSingleObjectEx(timer, 0, false)), expected);
            CloseHandle(timer).unwrap();
        }
        let queue = owned(event!(CreateTimerQueue()));
        DeleteTimerQueueEx(queue, Some(INVALID_HANDLE_VALUE)).unwrap();
    }
}

static WORK: AtomicU32 = AtomicU32::new(0);
static TIMER: AtomicU32 = AtomicU32::new(0);
static WAIT: AtomicU32 = AtomicU32::new(0);
static IO: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn local_thread(_: *mut c_void) -> u32 {
    17
}
unsafe extern "system" fn work(_: PTP_CALLBACK_INSTANCE, _: *mut c_void, _: PTP_WORK) {
    WORK.fetch_add(1, SeqCst);
}
unsafe extern "system" fn timer(_: PTP_CALLBACK_INSTANCE, _: *mut c_void, _: PTP_TIMER) {
    TIMER.fetch_add(1, SeqCst);
}
unsafe extern "system" fn signaled(
    _: PTP_CALLBACK_INSTANCE,
    _: *mut c_void,
    _: PTP_WAIT,
    status: u32,
) {
    WAIT.fetch_add(if status == WAIT_OBJECT_0.0 { 1 } else { 2 }, SeqCst);
}
unsafe extern "system" fn io(
    _: PTP_CALLBACK_INSTANCE,
    _: *mut c_void,
    _: *mut c_void,
    _: u32,
    _: usize,
    _: PTP_IO,
) {
    IO.fetch_add(1, SeqCst);
}

unsafe fn pools() {
    unsafe {
        let mut tid = 0;
        let handle = owned(event!(CreateThread(
            None,
            0,
            Some(local_thread),
            None,
            THREAD_CREATION_FLAGS(0),
            Some(&mut tid)
        )));
        assert_ne!(tid, 0);
        assert_eq!(
            event!(WaitForSingleObjectEx(handle, 15000, false)),
            WAIT_OBJECT_0
        );
        let mut code = 0;
        GetExitCodeThread(handle, &mut code).unwrap();
        assert_eq!(code, 17);
        CloseHandle(handle).unwrap();

        let pool = event!(CreateThreadpool(None)).unwrap();
        assert_ne!(pool.0, 0);
        SetThreadpoolThreadMaximum(pool, 2);
        SetThreadpoolThreadMinimum(pool, 1).unwrap();
        CloseThreadpool(pool);
        let group = event!(CreateThreadpoolCleanupGroup()).unwrap();
        assert_ne!(group.0, 0);
        CloseThreadpoolCleanupGroup(group);

        // Default-pool callbacks capture no pointers. Drain them before
        // making the final assertions and closing each callback object.
        let item = event!(CreateThreadpoolWork(Some(work), None, None)).unwrap();
        assert_ne!(item.0, 0);
        for _ in 0..3 {
            SubmitThreadpoolWork(item);
        }
        WaitForThreadpoolWorkCallbacks(item, false);
        CloseThreadpoolWork(item);
        assert_eq!(WORK.load(SeqCst), 3);

        let signal = owned(event!(CreateEventA(None, true, true, PCSTR::null())));
        let waiter = event!(CreateThreadpoolWait(Some(signaled), None, None)).unwrap();
        let clock = event!(CreateThreadpoolTimer(Some(timer), None, None)).unwrap();
        assert_ne!(waiter.0, 0);
        assert_ne!(clock.0, 0);
        SetThreadpoolWait(waiter, Some(signal), None);
        let due = FILETIME {
            dwLowDateTime: (-10000i32) as u32,
            dwHighDateTime: u32::MAX,
        };
        SetThreadpoolTimer(clock, Some(&due), 0, None);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        while (WAIT.load(SeqCst) == 0 || TIMER.load(SeqCst) == 0)
            && std::time::Instant::now() < deadline
        {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        SetThreadpoolWait(waiter, None, None);
        SetThreadpoolTimer(clock, None, 0, None);
        WaitForThreadpoolWaitCallbacks(waiter, false);
        WaitForThreadpoolTimerCallbacks(clock, false);
        CloseThreadpoolWait(waiter);
        CloseThreadpoolTimer(clock);
        CloseHandle(signal).unwrap();
        assert_eq!(WAIT.load(SeqCst), 1);
        assert_eq!(TIMER.load(SeqCst), 1);

        // Bind a fresh overlapped file without starting any I/O. It
        // remains open until the callback registration is drained.
        let path =
            std::path::PathBuf::from(std::env::args_os().nth(1).unwrap()).join("private.tmp");
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .custom_flags(0x40000000)
            .open(path)
            .unwrap();
        let h = HANDLE(file.as_raw_handle());
        assert!(!h.is_invalid());
        let binding = event!(CreateThreadpoolIo(h, Some(io), None, None)).unwrap();
        assert_ne!(binding.0, 0);
        WaitForThreadpoolIoCallbacks(binding, false);
        CloseThreadpoolIo(binding);
        assert_eq!(IO.load(SeqCst), 0);
        drop(file);
    }
}

fn main() {
    // SAFETY: this one-shot process owns every real handle. It uses only
    // fixed local entry points and process-lifetime atomic callback state.
    unsafe {
        inspect();
        signals();
        pools();
    }
}
