//! A host list's D3D12 list, with barrier calls joined
//! (`VICTORY_JOIN_BARRIERS=1`; off by default; A/B-able with
//! `VICTORY_AB=<s>,VICTORY_JOIN_BARRIERS`).
//!
//! The state changes the host asks for (`crate::list::ensure_state`, the
//! aliasing before a texture's first upload) and the title's own barriers
//! wait here instead of going to the list at once; they go, in the order
//! they were asked for, in one call, at the next use of the list for
//! anything else. Every use goes through [`Rec`]'s `Deref`, so nothing is
//! recorded before a barrier asked for earlier. In a replay of capture
//! replay5 joining the calls that had no work between them saved 2.4 ms of
//! 79.5 (2,490 calls joined, 1,619 of them a texture's state change after
//! its upload followed by the next texture's aliasing).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::{Acquire, Relaxed, Release}};

use windows::Win32::Graphics::Direct3D12::*;

/// Whether barriers are held now (`VICTORY_JOIN_BARRIERS=0` disables; default ON,
/// or its phase of `VICTORY_AB`).
pub(crate) fn on() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_JOIN_BARRIERS") {
        return on;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_JOIN_BARRIERS").is_none_or(|v| v != "0"))
}

/// Barriers held. Their resources are borrowed: the list's states hold the
/// textures (`HostList::transition`), and the title's barriers name what
/// the title keeps alive until the list has run.
struct Held(Vec<D3D12_RESOURCE_BARRIER>);

// SAFETY: borrowed interface pointers of free-threaded objects.
unsafe impl Send for Held {}

/// Since the last frame-rate line: barrier calls asked for while held, and
/// calls made of them.
pub(crate) static STATS: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

pub(crate) struct Rec {
    list: ID3D12GraphicsCommandList,
    any: AtomicBool,
    held: Mutex<Held>,
}

impl Rec {
    pub(crate) fn new(list: ID3D12GraphicsCommandList) -> Self {
        Self { list, any: AtomicBool::new(false), held: Mutex::new(Held(Vec::new())) }
    }

    /// Records `barriers` now, or holds them for the next use of the list.
    ///
    /// # Safety
    /// As `ResourceBarrier`'s: an open list, live resources.
    pub(crate) unsafe fn barriers(&self, barriers: &[D3D12_RESOURCE_BARRIER]) {
        if barriers.is_empty() {
            return;
        }
        if !on() {
            // (What was held while it was on goes first.)
            if self.any.load(Acquire) {
                self.flush();
            }
            // SAFETY: the caller's.
            unsafe { self.list.ResourceBarrier(barriers) };
            return;
        }
        let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
        // Flush `held` first whenever any incoming barrier conflicts with a held
        // barrier (same resource across Transition/Aliasing, or any global
        // Aliasing `(NULL, NULL)`). Pure UAV-vs-UAV overlaps with no GPU work in
        // between are redundant and deduplicated/subsumed below without flushing.
        if !held.0.is_empty() && barriers.iter().any(|b| held.0.iter().any(|h| conflicts(h, b))) {
            // SAFETY: as in `flush`.
            unsafe { self.list.ResourceBarrier(&held.0) };
            held.0.clear();
            STATS[1].fetch_add(1, Relaxed);
        }
        let mut has_global_uav = held.0.iter().any(is_global_uav);
        // SAFETY: a plain copy of the descriptions; nothing is released
        // through them (their pointers are borrowed, `ManuallyDrop`).
        for b in barriers {
            if is_global_uav(b) {
                if has_global_uav {
                    continue;
                }
                // A global UAV barrier (`pResource == NULL`) strictly subsumes
                // any targeted UAV barriers already waiting in this batch.
                held.0.retain(|h| !is_targeted_uav(h));
                has_global_uav = true;
            } else if is_targeted_uav(b) {
                // Already covered by a global UAV barrier or an identical
                // targeted UAV barrier in the same barrier batch.
                if has_global_uav {
                    continue;
                }
                let target = uav_target(b);
                if held.0.iter().any(|h| is_targeted_uav(h) && uav_target(h) == target) {
                    continue;
                }
            }
            held.0.push(unsafe { std::ptr::read(b) });
        }
        STATS[0].fetch_add(1, Relaxed);
        if !held.0.is_empty() {
            self.any.store(true, Release);
        }
    }

    /// What is held goes to the list, in one call.
    fn flush(&self) {
        let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
        self.any.store(false, Release);
        if held.0.is_empty() {
            return;
        }
        // SAFETY: the barriers were asked for on this open list, in order;
        // their resources are alive (`Held`).
        unsafe { self.list.ResourceBarrier(&held.0) };
        held.0.clear();
        STATS[1].fetch_add(1, Relaxed);
    }
}

/// Whether `b` is any UAV barrier (global or targeted).
fn is_uav(b: &D3D12_RESOURCE_BARRIER) -> bool {
    b.Type == D3D12_RESOURCE_BARRIER_TYPE_UAV
}

/// Whether `b` is a global (`pResource == NULL`) UAV barrier.
fn is_global_uav(b: &D3D12_RESOURCE_BARRIER) -> bool {
    // SAFETY: union arm matches `b.Type`; borrowed pointer read.
    unsafe {
        b.Type == D3D12_RESOURCE_BARRIER_TYPE_UAV && b.Anonymous.UAV.pResource.is_none()
    }
}

/// Whether `b` is a targeted (`pResource != NULL`) UAV barrier.
fn is_targeted_uav(b: &D3D12_RESOURCE_BARRIER) -> bool {
    // SAFETY: union arm matches `b.Type`; borrowed pointer read.
    unsafe {
        b.Type == D3D12_RESOURCE_BARRIER_TYPE_UAV && b.Anonymous.UAV.pResource.is_some()
    }
}

/// Whether `b` is a global (`pResourceBefore == NULL && pResourceAfter == NULL`)
/// aliasing barrier, which affects every placed resource and must not be merged
/// across earlier/later barriers.
fn is_global_aliasing(b: &D3D12_RESOURCE_BARRIER) -> bool {
    // SAFETY: union arm matches `b.Type`; borrowed pointer reads.
    unsafe {
        b.Type == D3D12_RESOURCE_BARRIER_TYPE_ALIASING
            && b.Anonymous.Aliasing.pResourceBefore.is_none()
            && b.Anonymous.Aliasing.pResourceAfter.is_none()
    }
}

/// Target interface pointer of a UAV barrier (`None` for global UAV).
fn uav_target(b: &D3D12_RESOURCE_BARRIER) -> Option<usize> {
    // SAFETY: union arm matches `b.Type`; borrowed pointer read.
    unsafe {
        if b.Type == D3D12_RESOURCE_BARRIER_TYPE_UAV {
            b.Anonymous.UAV.pResource.as_ref().map(|r| windows::core::Interface::as_raw(r) as usize)
        } else {
            None
        }
    }
}

/// Up to two resource interface pointers named by a barrier (`Aliasing` names
/// both `pResourceBefore` and `pResourceAfter`; `Transition` and targeted `UAV`
/// name one).
fn named_resources(b: &D3D12_RESOURCE_BARRIER) -> [Option<usize>; 2] {
    // SAFETY: the union's member matches `b.Type`; borrowed pointer reads.
    unsafe {
        match b.Type {
            D3D12_RESOURCE_BARRIER_TYPE_TRANSITION => [
                b.Anonymous.Transition.pResource.as_ref().map(|r| windows::core::Interface::as_raw(r) as usize),
                None,
            ],
            D3D12_RESOURCE_BARRIER_TYPE_ALIASING => [
                b.Anonymous.Aliasing.pResourceBefore.as_ref().map(|r| windows::core::Interface::as_raw(r) as usize),
                b.Anonymous.Aliasing.pResourceAfter.as_ref().map(|r| windows::core::Interface::as_raw(r) as usize),
            ],
            D3D12_RESOURCE_BARRIER_TYPE_UAV => [
                b.Anonymous.UAV.pResource.as_ref().map(|r| windows::core::Interface::as_raw(r) as usize),
                None,
            ],
            _ => [None, None],
        }
    }
}

/// Whether held barrier `held` and incoming barrier `next` conflict and require
/// flushing `held` first to preserve exact D3D12 ordering.
fn conflicts(held: &D3D12_RESOURCE_BARRIER, next: &D3D12_RESOURCE_BARRIER) -> bool {
    if is_global_aliasing(held) || is_global_aliasing(next) {
        return true;
    }
    if is_uav(held) && is_uav(next) {
        return false;
    }
    let a = named_resources(held);
    let b = named_resources(next);
    a.into_iter().flatten().any(|ra| b.into_iter().flatten().any(|rb| ra == rb))
}

impl std::ops::Deref for Rec {
    type Target = ID3D12GraphicsCommandList;

    /// The list, with what is held recorded first.
    fn deref(&self) -> &ID3D12GraphicsCommandList {
        if self.any.load(Acquire) {
            self.flush();
        }
        &self.list
    }
}

/// For the frame-rate line.
pub(crate) fn line(frames: f64) {
    let [asked, made] = [0, 1].map(|i| STATS[i].swap(0, Relaxed) as f64 / frames);
    if asked > 0.0 {
        tracing::info!(
            "barrier calls per frame (VICTORY_JOIN_BARRIERS): {asked:.0} asked for, {made:.0} made of them"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::ManuallyDrop;

    fn uav(addr: usize) -> D3D12_RESOURCE_BARRIER {
        let p = if addr == 0 {
            ManuallyDrop::new(None)
        } else {
            // SAFETY: synthetic sentinel resource pointer wrapped in ManuallyDrop so Drop is a no-op.
            ManuallyDrop::new(unsafe { std::mem::transmute::<usize, Option<ID3D12Resource>>(addr) })
        };
        D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                UAV: ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER { pResource: p }),
            },
        }
    }

    fn transition(addr: usize) -> D3D12_RESOURCE_BARRIER {
        // SAFETY: synthetic sentinel resource pointer wrapped in ManuallyDrop.
        let p = ManuallyDrop::new(unsafe { std::mem::transmute::<usize, Option<ID3D12Resource>>(addr) });
        D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                Transition: ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                    pResource: p,
                    Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                    StateBefore: D3D12_RESOURCE_STATE_COMMON,
                    StateAfter: D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                }),
            },
        }
    }

    fn aliasing(before: usize, after: usize) -> D3D12_RESOURCE_BARRIER {
        // SAFETY: synthetic sentinel resource pointers wrapped in ManuallyDrop.
        let pb = ManuallyDrop::new(if before == 0 {
            None
        } else {
            unsafe { std::mem::transmute::<usize, Option<ID3D12Resource>>(before) }
        });
        let pa = ManuallyDrop::new(if after == 0 {
            None
        } else {
            unsafe { std::mem::transmute::<usize, Option<ID3D12Resource>>(after) }
        });
        D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_ALIASING,
            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                Aliasing: ManuallyDrop::new(D3D12_RESOURCE_ALIASING_BARRIER {
                    pResourceBefore: pb,
                    pResourceAfter: pa,
                }),
            },
        }
    }

    #[test]
    fn conflicts_rules_respect_uav_transition_and_aliasing_semantics() {
        let a = 0x1000usize;
        let b = 0x2000usize;
        let c = 0x3000usize;
        // Pure UAV-vs-UAV never forces flush (deduplicated/subsumed in batch).
        assert!(!conflicts(&uav(a), &uav(a)));
        assert!(!conflicts(&uav(a), &uav(0)));
        assert!(!conflicts(&uav(0), &uav(a)));
        // Transition vs Transition or Transition vs UAV on same resource must flush.
        assert!(conflicts(&transition(a), &transition(a)));
        assert!(conflicts(&transition(a), &uav(a)));
        assert!(conflicts(&uav(a), &transition(a)));
        assert!(!conflicts(&transition(a), &transition(b)));
        // Aliasing checks BOTH pResourceBefore and pResourceAfter, plus global (NULL, NULL).
        assert!(conflicts(&transition(a), &aliasing(a, b)));
        assert!(conflicts(&aliasing(a, b), &transition(a)));
        assert!(conflicts(&aliasing(a, b), &transition(b)));
        assert!(conflicts(&aliasing(a, b), &aliasing(b, c)));
        assert!(!conflicts(&aliasing(a, b), &transition(c)));
        assert!(conflicts(&transition(a), &aliasing(0, 0)));
        assert!(conflicts(&aliasing(0, 0), &uav(a)));
        assert!(conflicts(&uav(0), &aliasing(0, 0)));
    }
}
