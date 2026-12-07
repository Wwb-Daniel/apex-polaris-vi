# Apex Polaris VI — RX 580 Edition

**Apex Polaris VI** es un paquete portable y preset de ingeniería de rendimiento diseñado específicamente para correr la build de consola en **AMD Radeon RX 580 / 2048SP (8 GB Polaris GCN4)** y PCs de **16 GB RAM** en Windows 10/11, logrando fluidez real sin degradar la calidad visual ni requerir GPU con Mesh Shaders por hardware.

> [!IMPORTANT]
> **No se incluyen archivos del juego ni nunca se incluirán.** Necesitas tu propia copia legal de la carpeta del juego (`game_scarlett_master.exe`).

---

## Resultados Medidos (RX 580 2048SP + Ryzen 5 5500 + 16 GB RAM)

Comparativa directa frente a la configuración por defecto en la misma PC:

| Métrica | Base | **Apex Polaris VI** | Mejora |
|---|---|---|---|
| **Settles de GPU** | `39.9 ms` | **`5.4 – 8.3 ms`** | **-79% a -86%** |
| **Espera en `Present`** | `26.1 ms` | **`2.2 ms`** | **-92%** |
| **CPU `preparing`** | `27.5 ms` | **`17.9 ms`** | **-35%** |
| **Emu Mesh Batch** | `6.3 draws/batch` (`292` flushes) | **`11.1 draws/batch`** (`191` flushes) | **+74% eficiencia** |
| **VRAM en uso** | `7,213 MB` (`+202 MB` over) | **`5,545 – 5,967 MB`** (`0 MB` over) | **-1.25 a -1.6 GB** |
| **Peor tirón de texturas** | `217.2 ms` | **`16.6 ms`** | **-92%** |
| **Frame Gen nativo (`2x`)** | Bloqueado bajo 15 FPS | **Desbloqueado (`~2.1 ms/frame`)** | **25 – 60 FPS fluidos** |

---

## Qué incluye este paquete

- **Preset Dorado `ExtraEnv` (30+ flags verificados, 0 invalidación de caché de shaders):**
  - `VICTORY_RELAY=2` (reactiva `CARD_STEPS=2`), `VICTORY_MESH_BATCH=16`, `VICTORY_JOIN_BARRIERS=1`, `VICTORY_RECOMP=1`, `VICTORY_EXACT_FENCE_WAIT=1`, `VICTORY_LATE_WAIT_LISTS=512`, `VICTORY_COMING_AT_SUBMIT=1`.
  - Reducción de CPU: `VICTORY_FRAME_VIEW_CACHE=1`, `VICTORY_TABLE_CONTENT_DEDUP=1`, `VICTORY_GUARD_LATER=1`, `VICTORY_LAND_COALESCE=1`, `VICTORY_SYNC_FINE=1`, `VICTORY_HEAP_PASS_LITE=1`, `VICTORY_HEAP_PASS_ASIDE=1`, `VICTORY_BIND_CACHE=1`, `VICTORY_TEXBACK_PARALLEL=1`.
  - Hilos afinados para CPUs de 6 núcleos / 12 hilos (`THIN=4`, `MAP=1`, `RECORD=3`, `UNDER=2`, `VIEW=2`, `WIDE=2`, `PIPELINE_WORKERS=2`, `TITLE_HIGHEST=-1`, `PROCESS_PRIORITY=above_normal`, `HELPER_PRIORITY=1`).
  - Anti-thrash de VRAM/RAM para 8 GB VRAM + 16 GB RAM (`POOL_FULLEST=1`, `TEXTURE_COMPACT=1`, `TEXTURE_IDLE_FLOOR_MS=15000`, `FILL_AHEAD=1`, `STAGING_LIMITS=1`, `VRAM_MARGIN_MB=300`, `L0_MAX_MB=2048`, `DSTORAGE_STAGING_MB=128`, `DSTORAGE_WORKERS=6`).
- **Skips de 0 pérdida visual:** `cableshadow` (`-1.65 ms` GPU), `bvhskin`, `sptrace` (manteniendo sombras principales, reflejos, agua, árboles, cielo y audio intactos).
- **Same-Card Frame Generation `2x` desbloqueado** (`@fg=2`, `@fg_min_fps=0`, `~2.1 ms/frame` en Polaris) + `Smooth Motion` activo.
- **Lanzador portable multi-PC (`Jugar-Apex-Polaris-VI.cmd`):** aplica la configuración automáticamente en cualquier PC sin sobreescribir la ruta del juego del usuario.

---

## Instalación Rápida

1. Descarga **`Apex-Polaris-VI-v1.0.0-RX580-Portable.zip`** desde la sección **[Releases](../../releases)**.
2. Descomprime en una carpeta normal (por ejemplo `C:\Juegos\Apex-Polaris-VI`).
3. Asegúrate de tener instalado **.NET 8 Desktop Runtime (x64)**.
4. Haz doble clic en **`Jugar-Apex-Polaris-VI.cmd`** *(NO ejecutar como Administrador)*.
5. En el launcher:
   - Haz clic en **Select / Browse** y elige tu carpeta donde está `game_scarlett_master.exe`.
   - Haz clic en **Prepare** *(solo la primera vez)*.
   - Haz clic en **Play**.

---

## Tuning Recomendado en AMD Adrenalin (RX 580 / 2048SP)

En **AMD Software: Adrenalin Edition → Rendimiento → Ajuste → Personalizado**:
- **Ajuste de energía:** `ON` → **Límite de energía `+50%`**
- **Ajuste de VRAM:** `ON` → **Temporización de memoria: Nivel 1** (`1750 MHz` stock)
- **Ajuste del ventilador:** `ON` → **Cero RPM: `OFF`**

---

## Créditos y Licencias

Construido sobre el excelente trabajo open-source de la comunidad:
- **VIctory** (Marvisak y colaboradores)
- **Simo (`@Nharzallah`)** y **Old Wolf `v0.3.2` (`bymsec/victory-rx580`)**
- Optimización, ingeniería inversa, preset multi-PC y empaquetado: **Víctor de Jesús (BVX LAB)**

Ver [LICENSE](LICENSE) y [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt).
