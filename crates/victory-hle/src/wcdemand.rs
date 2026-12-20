//! The title's write-combined heap, committed on demand as it is used.
//!
//! Ported from Project Kovak (`crates/kovak-gpu/src/wcdemand.rs`, GPL-3.0-or-later).
//!
//! The title commits its entire console write-combined heap upfront at start
//! (`xmem_init_memtype_heaps`), holding hundreds of MiB to multiple GiB of
//! commit charge even when only a fraction is live. Its allocator keeps its
//! metadata outside the heap and routes every allocation and free through
//! `xmem_extheap_alloc_vfn` and `xmem_extheap_free_vfn`.
//!
//! When those two entries are hooked before title code runs ([`arm`]), the
//! `XMemVirtualAlloc` reservation matching [`WC_HEAP`] drops `MEM_COMMIT`
//! ([`on_demand`]), commits each allocation's pages on return from
//! `xmem_extheap_alloc_vfn` ([`allocated`]), and decommits pages no live
//! neighbour shares before `xmem_extheap_free_vfn` hands the range back
//! ([`freeing`]).
//!
//! Because console memory stays readable after free, a vectored exception
//! handler catches any access to a decommitted page inside the reservation,
//! commits that 4 KiB page on the fly, and resumes execution cleanly.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};

use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_DECOMMIT, VirtualAlloc, VirtualFree};

/// Host 4 KiB page size.
const PAGE: usize = 4096;

/// Console `XMemVirtualAlloc(kind, flags, protect)` signature of the title's
/// write-combined heap (`PAGES_2M | MEM_RESERVE | MEM_COMMIT`, flags `0x283`,
/// `PAGE_READWRITE | PAGE_WRITECOMBINE | GPU_READ_WRITE`).
const WC_HEAP: (u32, u64, u32) = (0x2000_3000, 0x283, 0x2404);

/// The title's allocator object for the write-combined heap, 0 until [`arm`].
static ALLOCATOR: AtomicUsize = AtomicUsize::new(0);
/// The heap's reservation `[base, end)` and host commit protection, 0 until [`reserved`].
static RANGE: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
static PROTECT: AtomicUsize = AtomicUsize::new(0);
/// Live allocations by address -> byte length.
static LIVE: Mutex<BTreeMap<usize, usize>> = Mutex::new(BTreeMap::new());
/// Counters: [0]=committed_now, [1]=committed_peak, [2]=veh_fault_commits,
/// [3]=commit_failures, [4]=alloc_commits, [5]=decommits.
static COUNTS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

/// Snapshot of on-demand write-combined heap statistics.
#[derive(Debug, Clone, Copy, Default)]
pub struct Summary {
    pub committed_now: u64,
    pub committed_peak: u64,
    pub veh_commits: u64,
    pub commit_failures: u64,
    pub alloc_commits: u64,
    pub decommits: u64,
}

/// Arms on-demand commit for the write-combined heap allocator object at
/// `allocator`. Must be called before title code runs, only after both entry
/// hooks are installed.
pub fn arm(allocator: usize) {
    ALLOCATOR.store(allocator, Relaxed);
}

/// Whether `on_demand` commit has been armed for this run.
pub fn is_armed() -> bool {
    ALLOCATOR.load(Relaxed) != 0
}

/// Whether an `XMemVirtualAlloc` reservation with `(kind, flags, protect)` is
/// the title's write-combined heap and should be reserved without `MEM_COMMIT`.
pub fn on_demand(kind: u32, flags: u64, protect: u32) -> bool {
    ALLOCATOR.load(Relaxed) != 0 && (kind, flags, protect) == WC_HEAP
}

/// Records the reserved write-combined heap `[base, base + len)` and installs
/// the vectored exception handler for accesses outside live allocations.
pub fn reserved(base: usize, len: usize, protect: u32) {
    PROTECT.store(protect as usize, Relaxed);
    RANGE[1].store(base.saturating_add(len), Relaxed);
    RANGE[0].store(base, Relaxed);
    install();
}

fn in_range(at: usize) -> bool {
    let base = RANGE[0].load(Relaxed);
    base != 0 && base <= at && at < RANGE[1].load(Relaxed)
}

fn live() -> std::sync::MutexGuard<'static, BTreeMap<usize, usize>> {
    LIVE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Commits the 4 KiB pages covering `[at, at + len)` when `allocator` is the
/// armed write-combined heap allocator.
pub fn allocated(allocator: usize, at: usize, len: usize) {
    if at == 0 || allocator != ALLOCATOR.load(Relaxed) || !in_range(at) {
        return;
    }
    let len = len.max(1);
    let (from, to) = (at & !(PAGE - 1), (at + len).next_multiple_of(PAGE));
    let mut live = live();
    live.insert(at, len);
    // SAFETY: pages inside our own reserved range; committing an already-committed
    // page is a no-op on Windows.
    let done = unsafe { VirtualAlloc(from as *const _, to - from, MEM_COMMIT, PROTECT.load(Relaxed) as u32) };
    COUNTS[4].fetch_add(1, Relaxed);
    if done.is_null() {
        let error = std::io::Error::last_os_error();
        COUNTS[3].fetch_add(1, Relaxed);
        tracing::error!(
            at = format_args!("{at:#x}"),
            len,
            %error,
            "write-combined heap: an allocation's pages could not be committed"
        );
        return;
    }
    let now = COUNTS[0].fetch_add((to - from) as u64, Relaxed) + (to - from) as u64;
    COUNTS[1].fetch_max(now, Relaxed);
}

/// Decommits whole 4 KiB pages belonging exclusively to the allocation at `at`
/// before the title's allocator frees the range.
pub fn freeing(allocator: usize, at: usize) {
    if at == 0 || allocator != ALLOCATOR.load(Relaxed) || !in_range(at) {
        return;
    }
    let mut live = live();
    let Some(len) = live.remove(&at) else {
        return;
    };
    let below = live.range(..at).next_back().map_or(0, |(&a, &n)| a + n);
    let above = live.range(at..).next().map_or(usize::MAX, |(&a, _)| a);
    let from = (at & !(PAGE - 1)).max(below.next_multiple_of(PAGE));
    let to = (at + len).next_multiple_of(PAGE).min(above & !(PAGE - 1));
    let span = ((at + len).next_multiple_of(PAGE) - (at & !(PAGE - 1))) as u64;
    COUNTS[0].fetch_sub(span, Relaxed);
    if from < to {
        // SAFETY: whole pages inside our reservation that no remaining live
        // allocation touches; the title allocator has not reclaimed the range yet.
        unsafe { VirtualFree(from as *mut _, to - from, MEM_DECOMMIT) };
        COUNTS[5].fetch_add(1, Relaxed);
    }
}

/// Returns current statistics if on-demand commit was activated for a heap.
pub fn summary() -> Option<Summary> {
    if RANGE[0].load(Relaxed) == 0 {
        return None;
    }
    Some(Summary {
        committed_now: COUNTS[0].load(Relaxed),
        committed_peak: COUNTS[1].load(Relaxed),
        veh_commits: COUNTS[2].load(Relaxed),
        commit_failures: COUNTS[3].load(Relaxed),
        alloc_commits: COUNTS[4].load(Relaxed),
        decommits: COUNTS[5].load(Relaxed),
    })
}

/// Installs the vectored exception handler once so any post-free access inside
/// the reserved write-combined heap faults in a committed page cleanly.
fn install() {
    use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, NTSTATUS};
    use windows_sys::Win32::System::Diagnostics::Debug::{
        AddVectoredExceptionHandler, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS,
    };
    unsafe extern "system" fn outside(info: *mut EXCEPTION_POINTERS) -> i32 {
        // SAFETY: Windows passes a valid exception pointer to VEH callbacks.
        let r = unsafe { &*(*info).ExceptionRecord };
        if r.ExceptionCode != EXCEPTION_ACCESS_VIOLATION as NTSTATUS || r.NumberParameters < 2 {
            return EXCEPTION_CONTINUE_SEARCH;
        }
        let (what, at) = (r.ExceptionInformation[0], r.ExceptionInformation[1]);
        if what > 1 || !in_range(at) {
            return EXCEPTION_CONTINUE_SEARCH;
        }
        let page = at & !(PAGE - 1);
        // SAFETY: committing one 4 KiB page inside our reservation; no lock is
        // taken so a concurrent free simply faults once more if needed.
        if unsafe { VirtualAlloc(page as *const _, PAGE, MEM_COMMIT, PROTECT.load(Relaxed) as u32) }.is_null() {
            return EXCEPTION_CONTINUE_SEARCH;
        }
        if COUNTS[2].fetch_add(1, Relaxed) < 8 {
            tracing::warn!(
                at = format_args!("{at:#x}"),
                code = format_args!("{:#x}", r.ExceptionAddress as usize),
                write = what == 1,
                "write-combined heap: access outside live allocation; page committed via VEH"
            );
        }
        EXCEPTION_CONTINUE_EXECUTION
    }
    static ONCE: std::sync::Once = std::sync::Once::new();
    // SAFETY: registers a process-wide first-chance VEH handler.
    ONCE.call_once(|| unsafe {
        AddVectoredExceptionHandler(1, Some(outside));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::Memory::{
        MEM_RELEASE, MEM_RESERVE, MEMORY_BASIC_INFORMATION, PAGE_READWRITE, VirtualQuery,
    };
    const MEM_WRITE_WATCH: u32 = 0x0020_0000;

    #[test]
    fn on_demand_commits_decommits_preserves_neighbours_and_veh_recovers() {
        const FAKE_ALLOC: usize = 0x1234_5678;
        const SIZE: usize = 16 * PAGE;

        // Reserve with MEM_WRITE_WATCH (no MEM_COMMIT), mirroring XMemVirtualAlloc.
        // SAFETY: allocating a private test reservation.
        let base = unsafe {
            VirtualAlloc(std::ptr::null(), SIZE, MEM_RESERVE | MEM_WRITE_WATCH, PAGE_READWRITE)
        } as usize;
        assert_ne!(base, 0, "VirtualAlloc(MEM_RESERVE | MEM_WRITE_WATCH) failed");

        arm(FAKE_ALLOC);
        assert!(on_demand(0x2000_3000, 0x283, 0x2404));
        assert!(!on_demand(0x2000_3000, 0x283, 0x0004));
        reserved(base, SIZE, PAGE_READWRITE);

        // Two allocations sharing page 1: [0, 5000) covers pages 0..=1,
        // [6000, 10000) covers pages 1..=2.
        let a = base;
        let b = base + 6000;
        allocated(FAKE_ALLOC, a, 5000);
        allocated(FAKE_ALLOC, b, 4000);

        // SAFETY: pages 0..=2 are committed.
        unsafe {
            *(a as *mut u32) = 0xCAFE_BABE;
            *(b as *mut u32) = 0xDEAD_BEEF;
            assert_eq!(*(a as *const u32), 0xCAFE_BABE);
            assert_eq!(*(b as *const u32), 0xDEAD_BEEF);
        }

        // Free `a`: page 0 must decommit, page 1 MUST remain committed for `b`.
        freeing(FAKE_ALLOC, a);
        let mut mbi0 = std::mem::MaybeUninit::<MEMORY_BASIC_INFORMATION>::zeroed();
        let mut mbi1 = std::mem::MaybeUninit::<MEMORY_BASIC_INFORMATION>::zeroed();
        // SAFETY: querying our own reservation.
        unsafe {
            assert_ne!(VirtualQuery(base as *const _, mbi0.as_mut_ptr(), size_of::<MEMORY_BASIC_INFORMATION>()), 0);
            assert_ne!(VirtualQuery((base + PAGE) as *const _, mbi1.as_mut_ptr(), size_of::<MEMORY_BASIC_INFORMATION>()), 0);
            assert_eq!(mbi0.assume_init().State, MEM_RESERVE, "page 0 should be decommitted");
            assert_eq!(mbi1.assume_init().State, MEM_COMMIT, "shared page 1 must stay committed");
            assert_eq!(*(b as *const u32), 0xDEAD_BEEF);
        }

        // Reading decommitted page 0 triggers the VEH, commits the page, and returns 0.
        // SAFETY: VEH commits page 0 cleanly inside our reservation.
        let recovered = unsafe { std::ptr::read_volatile(a as *const u32) };
        assert_eq!(recovered, 0);
        assert!(summary().unwrap().veh_commits >= 1);

        // Clean up global state and free reservation.
        freeing(FAKE_ALLOC, b);
        ALLOCATOR.store(0, Relaxed);
        RANGE[0].store(0, Relaxed);
        RANGE[1].store(0, Relaxed);
        // SAFETY: freeing our test reservation.
        unsafe { VirtualFree(base as *mut _, 0, MEM_RELEASE) };
    }
}
