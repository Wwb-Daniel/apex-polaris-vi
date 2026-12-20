//! Entry hooks for on-demand commit/decommit of the title's write-combined heap.
//!
//! Ported from Project Kovak (`apps/kovak/src/hooks.rs` + `crates/kovak-game/src/hooks.rs`,
//! GPL-3.0-or-later) for retail Series X/S build 1.0.2.1.
//!
//! Hooks `xmem_extheap_alloc_vfn` and `xmem_extheap_free_vfn` via
//! `victory_loader::callhook`, then arms `victory_hle::wcdemand` so the
//! write-combined heap is reserved (`MEM_RESERVE`) instead of committed upfront
//! and pages are committed/decommitted per live allocation.
//!
//! Opt out with `VICTORY_WC_DEMAND=0` (or `off`).

use std::cell::RefCell;
use std::sync::atomic::{AtomicUsize, Ordering};

use victory_loader::callhook::{Regs, after_stub, hook_entry};

struct Sites {
    blake3: &'static str,
    wc_heap_allocator: usize,
    wc_heap_alloc_rva: usize,
    wc_heap_alloc_prologue: &'static [u8],
    wc_heap_free_rva: usize,
    wc_heap_free_prologue: &'static [u8],
}

const SITES: &[Sites] = &[Sites {
    blake3: "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93",
    wc_heap_allocator: 0x71C_2808,
    // push r14; push rsi; push rdi; push rbx; sub rsp, 28h
    wc_heap_alloc_rva: 0x221_A620,
    wc_heap_alloc_prologue: &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28],
    // push rsi; push rdi; push rbx; sub rsp, 20h
    wc_heap_free_rva: 0x53E_A000,
    wc_heap_free_prologue: &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20],
}];

static TARGET_ALLOCATOR: AtomicUsize = AtomicUsize::new(0);
static AFTER_ALLOC_STUB: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    /// Stack of `(original_return_addr, allocator, size)` for in-flight
    /// `xmem_extheap_alloc_vfn` calls belonging to the write-combined heap.
    static PENDING_ALLOCS: RefCell<Vec<(u64, usize, usize)>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "C" fn before_alloc(regs: *mut Regs) {
    // SAFETY: `callhook` passes a valid mutable pointer to the saved registers.
    let r = unsafe { &mut *regs };
    let allocator = r.rcx as usize;
    if allocator != TARGET_ALLOCATOR.load(Ordering::Relaxed) {
        return;
    }
    let stub = AFTER_ALLOC_STUB.load(Ordering::Relaxed);
    if stub == 0 {
        return;
    }
    let size = r.rdx as usize;
    PENDING_ALLOCS.with(|stack| stack.borrow_mut().push((r.ret, allocator, size)));
    r.ret = stub as u64;
}

unsafe extern "C" fn after_alloc(rax: u64, ret_slot: *mut u64) {
    let (orig_ret, allocator, size) = PENDING_ALLOCS
        .with(|stack| stack.borrow_mut().pop())
        .expect("wcdemand after_alloc without matching before_alloc");
    // SAFETY: `callhook::after_stub` passes the writable return-address slot.
    unsafe { *ret_slot = orig_ret };
    victory_hle::wcdemand::allocated(allocator, rax as usize, size);
}

unsafe extern "C" fn before_free(regs: *mut Regs) {
    // SAFETY: `callhook` passes a valid pointer to the saved registers.
    let r = unsafe { &*regs };
    victory_hle::wcdemand::freeing(r.rcx as usize, r.rdx as usize);
}

fn enabled() -> bool {
    !std::env::var("VICTORY_WC_DEMAND")
        .ok()
        .is_some_and(|v| matches!(v.trim(), "0" | "off" | "OFF" | "false" | "FALSE"))
}

/// Installs the write-combined heap alloc/free entry hooks for known builds
/// and arms on-demand commit in `victory_hle::wcdemand`.
///
/// # Safety
/// `base..base + size` must be the mapped title image and no title thread may
/// have started executing yet.
pub unsafe fn install(base: usize, size: usize, blake3_hex: &str) {
    if !enabled() {
        println!("wc heap        committed upfront (VICTORY_WC_DEMAND=0)");
        return;
    }
    let Some(s) = SITES.iter().find(|s| s.blake3.eq_ignore_ascii_case(blake3_hex)) else {
        return;
    };
    if s.wc_heap_allocator >= size
        || s.wc_heap_alloc_rva + s.wc_heap_alloc_prologue.len() > size
        || s.wc_heap_free_rva + s.wc_heap_free_prologue.len() > size
    {
        tracing::warn!("wc heap: site RVAs out of image bounds ({size:#x}); leaving heap committed upfront");
        return;
    }
    let alloc_at = base + s.wc_heap_alloc_rva;
    let free_at = base + s.wc_heap_free_rva;
    // Verify BOTH prologues before patching either function.
    // SAFETY: `base..base + size` is the mapped title image.
    let alloc_ok = unsafe {
        std::slice::from_raw_parts(alloc_at as *const u8, s.wc_heap_alloc_prologue.len())
            == s.wc_heap_alloc_prologue
    };
    let free_ok = unsafe {
        std::slice::from_raw_parts(free_at as *const u8, s.wc_heap_free_prologue.len())
            == s.wc_heap_free_prologue
    };
    if !alloc_ok || !free_ok {
        tracing::warn!(
            alloc_ok,
            free_ok,
            "wc heap: unexpected prologue bytes; leaving write-combined heap committed upfront"
        );
        return;
    }
    let stub = match after_stub(after_alloc) {
        Ok(stub) => stub,
        Err(e) => {
            tracing::warn!("wc heap: failed to create after_stub: {e:#}");
            return;
        }
    };
    let allocator = base + s.wc_heap_allocator;
    TARGET_ALLOCATOR.store(allocator, Ordering::Relaxed);
    AFTER_ALLOC_STUB.store(stub, Ordering::Release);

    // SAFETY: no title thread runs yet, both prologues matched above.
    if let Err(e) = unsafe { hook_entry(alloc_at, s.wc_heap_alloc_prologue, before_alloc) } {
        tracing::warn!("wc heap: hook on xmem_extheap_alloc_vfn failed: {e:#}");
        return;
    }
    if let Err(e) = unsafe { hook_entry(free_at, s.wc_heap_free_prologue, before_free) } {
        tracing::warn!("wc heap: hook on xmem_extheap_free_vfn failed: {e:#}");
        return;
    }
    victory_hle::wcdemand::arm(allocator);
    println!(
        "wc heap        on-demand commit armed (alloc +{:#x}, free +{:#x}; VICTORY_WC_DEMAND=0 disables)",
        s.wc_heap_alloc_rva, s.wc_heap_free_rva
    );
}

/// Logs final on-demand write-combined heap stats at process shutdown.
pub fn log_summary() {
    if let Some(s) = victory_hle::wcdemand::summary() {
        tracing::info!(
            committed_now_mb = s.committed_now >> 20,
            committed_peak_mb = s.committed_peak >> 20,
            alloc_commits = s.alloc_commits,
            decommits = s.decommits,
            veh_commits = s.veh_commits,
            commit_failures = s.commit_failures,
            "write-combined heap on-demand summary"
        );
    }
}
