# Apex Polaris VI — RX 580 Edition (`v2.0.0`)

**Apex Polaris VI** is an open-source Windows x64 Xbox Series compatibility runtime fork and native Tauri launcher engineered specifically for legacy **AMD Polaris (GCN4 / Wave64)** GPUs lacking hardware mesh shaders — tested and tuned on a physical **AMD Radeon RX 580 2048SP 8 GB + AMD Ryzen 5 3600 + 16 GB RAM**.

Built as a full-source **GPL-3.0-or-later** continuation of the VIctory / Simo / `bymsec/victory-rx580` runtime, **Apex Polaris VI v2.0.0** replaces the legacy launcher with a lightweight native **Apex Polaris VI** launcher (`launcher-gui/`), adds targeted CPU/shader optimizations for Polaris, and eliminates multi-second open-world driving freezes on 16 GB RAM / 8 GB VRAM systems.

> [!IMPORTANT]
> **No game files, assets, or copyrighted binaries are included and none ever will be.** You must supply your own legally owned Xbox Series title folder containing `game_scarlett_master.exe`.

---

## Verified Gameplay Proof & Benchmarks (`v2.0.0`)

Measured on physical hardware (**AMD Radeon RX 580 2048SP 8 GB**, **AMD Ryzen 5 3600 6C/12T**, **16 GB DDR4 RAM**, Windows 10 22H2, `1280×720`, Series S profile, **Native — Frame Generation OFF**):

- **Session length:** **36 minutes continuous open-world driving** (`0` crashes, `0` device removals, `0` multi-second driving freezes)
- **Full 16m25s unedited driving video proof:** attached directly to the [v2.0.0 GitHub Release](https://github.com/Wwb-Daniel/apex-polaris-vi/releases/tag/v2.0.0) (`Apex-Polaris-VI-v2.0.0-RX580-16min-Driving-Proof.mp4`)

| Metric (399 samples, 36 min in-world) | Measured Value |
|---|---|
| **Median Native World FPS** | **`12.3 FPS`** (cruising minutes 18–36: **`12.4 – 14.4 FPS`**) |
| **10% Low Native FPS** | **`10.1 FPS`** |
| **Peak FPS** | **`29.7 FPS`** |
| **Median Draw Calls / Frame** | **`4,158 draws/frame`** |
| **Shader / Pipeline Drops** | **`0` dropped** (warm cache) |
| **Crashes / TDRs / Multi-second Driving Freezes** | **`0`** |

### Minute-by-Minute World Telemetry (`victory_simo_011514/run.log`)
- Minutes 7–17 (dense city driving, `3,590–6,690` draws/frame): **`11.1 – 12.7 FPS`** steady (`80–91 ms/frame`)
- Minutes 18–30 (open-world highway & city cruising, `2,183–4,416` draws/frame): **`11.7 – 14.0 FPS`** steady (`72–86 ms/frame`)
- Minute 36 (end of 36-min session, zero memory degradation): **`14.4 FPS`** (`70 ms/frame`, `13.4–14.8 FPS` range)

---

## What's New in `v2.0.0` (Full Source Included)

### 1. Bounded 1,024-Shard `texture_layout` CPU Cache (`crates/victory-gpu/src/resource.rs`)
- Adapted from the sharded layout cache pattern proven in PengVIn `0.3.0` and VODKA `0.8.0`.
- Caches `Option<Arc<texture::Texture>>` across 1,024 `RwLock` shards (capped at 16 entries/shard) so repeated streaming and descriptor queries avoid recomputing addrlib mip chains and allocating `Vec<Plane>` / `Vec<Mip>` on every call.
- Zero visual side effects, zero shader cache invalidation, always enabled.

### 2. Opt-in `VICTORY_LEGACY_MUL_ADD_ZERO=1` Fast Path for Polaris (`crates/victory-shader/src/emit/{mod.rs,lower.rs}`)
- Ported from `cgz12345/vodka-legacy` PR #169 (`lucabae`, A/B verified **+4.0% native FPS** on RX 580 2048SP 8 GB).
- Because AMD Polaris is native Wave64 (`WaveLaneCountMin = 64`), `set_host_rdna()` evaluates to `false`, causing every `v_mul_legacy_f32` / `v_mac_legacy_f32` / `v_mad_legacy_f32` to emit 5 instructions (`mul` + 2 `fcmp` + `or` + `select`).
- With `VICTORY_LEGACY_MUL_ADD_ZERO=1`, `emit_legacy_product` lowers legacy products to `a * b + 0.0` (folded into hardware FMA). Automatically tracked in `VICTORY_SHADER_SWITCHES` / `translation_fingerprint()` to keep strict (`=0`) and fast (`=1`) shader caches isolated.

### 3. Zero-Freeze Driving Memory Profile for 8 GB Polaris + 16 GB RAM
Forensic log analysis identified why 16 GB RAM + 8 GB RX 580 systems suffered 0.5–5.4 second freezes while driving fast:
- Disabled `VICTORY_TEXTURE_STORE=0` (previously held up to **4.1 GB** in RAM + wrote 30k+ `.lv` files to disk, pushing 16 GB hosts into pagefile thrashing where GPU utilization collapsed to 1–18%).
- Disabled `VICTORY_TEXTURE_COMPACT=0` (eliminates >200 ms compaction stalls during city streaming).
- Tuned `VICTORY_STAGING_RAM_RESERVE_MB=1536`, `VICTORY_VRAM_MARGIN_MB=256`, `VICTORY_L0_MAX_MB=1536`, `VICTORY_TEXTURE_IDLE_FLOOR_MS=15000`, `VICTORY_WINDOW_IDLE_MS=15000`, and `VICTORY_MESH_PACKED=0`.

### 4. Native `Apex Polaris VI` Launcher (`launcher-gui/`)
- Lightweight Rust + Tauri desktop launcher (`ApexPolarisVI.exe`, ~4.6 MB, no .NET 8 runtime required) replacing the old wrapper.
- Ships with the verified **Apex Polaris VI — Zero-Freeze RX 580** profile out of the box, live mod-menu switches, hardware detector, and automatic reuse of existing shader caches.

---

## Requirements

- **OS:** Windows 10 (22H2) or Windows 11, 64-bit
- **CPU:** x86-64 with AVX2 (tested on AMD Ryzen 5 3600 6C/12T)
- **GPU:** AMD Radeon RX 580 / RX 580 2048SP / RX 480 / RX 570 (Polaris GCN4, 8 GB VRAM recommended, D3D12 Agility SDK included)
- **RAM:** 16 GB physical RAM + SSD page file (System Managed or >= 24 GB fixed)
- **Game files:** Your own legal Xbox Series copy (`game_scarlett_master.exe`)

---

## Quick Start (Prebuilt Release)

1. Download `Apex-Polaris-VI-v2.0.0-RX580.zip` from **[Releases](https://github.com/Wwb-Daniel/apex-polaris-vi/releases/tag/v2.0.0)**.
2. Extract to a writable folder on an SSD (e.g. `C:\Games\ApexPolarisVI`).
3. Run **`ApexPolarisVI.exe`**, select your `game_scarlett_master.exe`, keep the default **Apex Polaris VI — Zero-Freeze RX 580** profile, and click **Play**.
4. Wait for the one-time first-run shader cache build to finish; subsequent launches enter the world quickly.

---

## Build from Source

Requires Rust (`x86_64-pc-windows-gnu` + LLVM-MinGW `ld.lld` as configured in `.cargo/config.toml`):

```powershell
# 1. Build the Xbox Series D3D12 runtime (victory.exe)
cargo build --release -p victory

# 2. Verify D3D12 Agility SDK PE exports
llvm-objdump -p target\release\victory.exe | Select-String D3D12SDK

# 3. Run unit tests for our Polaris optimizations
cargo test -p victory-shader --lib legacy_mul_add_zero
cargo test -p victory-gpu --lib texture_layout_cache

# 4. Build the native GUI launcher (ApexPolarisVI.exe)
cd launcher-gui\src-tauri
cargo build --release
```

---

## Credits & Upstream Attribution

This project stands on the shoulders of the open-source Xbox Series compatibility community:
- **[Marvisak/VIctory](https://github.com/Marvisak/VIctory)** — Original Xbox Series D3D12 compatibility runtime by Marvisak and contributors
- **Simo ([@Nharzallah](https://x.com/Nharzallah))** — Polaris / RX 580 mesh-shader emulation fork of VIctory
- **[bymsec/victory-rx580](https://github.com/bymsec/victory-rx580)** — RX 580 Wave64 tuning, shader replacements, skip lists, and mod menu
- **[cgz12345/vodka-legacy](https://github.com/cgz12345/vodka-legacy) (PR #169 by `lucabae`)** — `LEGACY_MUL_ADD_ZERO` opt-in Polaris shader lowering
- **PengVIn / VODKA** — Bounded 1,024-shard `texture_layout` CPU cache pattern
- **Biskwit (`VIctory-reloaded`)**, **ToLIManl (`VIctory-Hydra`)**, **Dathinel (`victory-4gb`)**, **vix0e0e (`VIctory-LITE`)**, **Project Kovak** — Upstream runtime, memory, and AMD fixes
- **Victor de Jesus (BVX LAB / `@Wwb-Daniel`)** — Apex Polaris VI integration, sharded layout cache port, `VICTORY_LEGACY_MUL_ADD_ZERO` port, zero-freeze 16 GB RAM driving profile, and native Tauri launcher

## License

**GPL-3.0-or-later** — see [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt). Full corresponding source code for every released binary is published in this repository.
