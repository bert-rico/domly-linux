# BRAND.md

## DomlyOS — Data and on-device models, locally yours

> **Origin:** DomlyOS is named after **Dominik** and **Lylah**, the children of the founder. In the foundational spirit of open source, it honors the tradition of **Debian** (named in 1993 by Ian Murdock after Debra and Ian), bridging deep personal dedication with the future of local-first data systems.

---

## 1. Brand Narrative & Purpose

DomlyOS (*DOM-lee*) is an ultra-lightweight, cryptographically hardened, glassmorphic, and local-AI-native Linux distribution on Debian 13. It is engineered specifically for **data engineers, data scientists, and systems developers** who build on local silicon.

### The Problem It Solves
Most operating systems treat local data engineering and machine learning as user-space afterthoughts:
- **Environment Drift:** Fragile Python environments, broken CUDA dependencies, and unmanaged notebook states.
- **OOM Catastrophes:** Runaway analytical queries freezing the entire graphical session.
- **Secret Sprawl:** API keys, database DSNs, and credentials leaking into agent workspaces and MCP configs.
- **Visual Friction:** Clunky, uninspired tools when working with Parquet, Iceberg, and local GGUFs.

### The Domly Promise
DomlyOS proves that a data-native OS can be **ultra-secure and immutable**, **ultra-lightweight on resources**, **vibrant and keyboard-fast like Omarchy**, and **as spatially intuitive and beautiful as macOS**—all while keeping your data and on-device models completely at home.

---

## 2. Core Brand Pillars

```text
+--------------------------------------------------------------------------+
|                                DOMLYOS                                 |
|               Data & On-device Models, Locally Yours                     |
+--------------------+--------------------+--------------------+-----------+
|    LOCAL-FIRST     |    OOM-ISOLATED    |   CRYPTOGRAPHIC    | GLASS-    |
|    INTELLIGENCE    |     ERGONOMICS     |    SOVEREIGNTY     | MORPHIC   |
|                    |                    |                    | CRAFT     |
| Llama-server &     | Systemd slices for | Signed UKIs,       | Single    |
| DuckDB 2.0.0,      | workloads so the   | dm-verity /usr,    | QML shell |
| completely offline | desktop never      | SOPS + age, and    | with      |
| by default.        | freezes.           | Schema-Only MCP.   | adaptive  |
|                    |                    |                    | battery   |
|                    |                    |                    | guard.    |
+--------------------+--------------------+--------------------+-----------+
```

1. **Local-First Intelligence:** Models and analytical engines run directly on your own hardware. Your prompt, data, and insights never leave your machine unless you explicitly send them.
2. **OOM-Isolated Ergonomics:** Systemd slices separate the graphical desktop from heavy analytical workloads, preventing runaway queries or model weights from locking your session.
3. **Cryptographic Sovereignty:** Signed UEFI Secure Boot UKIs, read-only `dm-verity` system partitions, in-memory secret injection (`SOPS` + `age`), and a hard Schema-Only MCP firewall.
4. **Glassmorphic Craft:** Visual beauty and keyboard velocity are not mutually exclusive. A single-process QML shell offers dual-Kawase blur and fluid motion without bloating your RAM.

---

## 3. The Backronym & Motto

### D.O.M.L.Y.
> **D**ata & **O**n-device **M**odels, **L**ocally **Y**ours

### Secondary Philosophy
> **"Keep Your Data Domains at Home"**
*Domain* and *domestic* both stem from Latin *domus* (home). DomlyOS is the home for your data domains.

---

## 4. Visual Identity & Design System

> **Source of truth:** `docs/design-system/` — `tokens.json` / `tokens.css` (color, type, space, radius, shadow, blur), the component docs, and the Logos assets. This section summarizes; the design system governs.

### 4.1 The Mark & Lockup

The brand is a hexagonal wireframe cube drawn in optical glass, split the way its namesakes are: cool cyan and blue on the left (Dom), warm orange and coral on the right (Lylah). Node dots and hairline connective lines echo the 1.5px icon stroke.

- **The lockup** (`assets/Logos/domly-lockup-dark.jpg`, 2048 x 2048): the mark above the "DomlyOS" wordmark on the `ground` navy, with the "OS" set in the brand gradient and the tagline beneath. Use for first boot, the website and anywhere the brand introduces itself.
- **The mark** (`assets/Logos/domly-mark.jpg`, 512 x 512): the cube alone on white. Use for the boot splash on light grounds, favicons and small placements.

Rules:

- Prefer the dark lockup on `ground`. The mark alone sits on white or `ground`.
- Clear space around the mark equals the radius of one corner node times four.
- Minimum size: mark 24px (top bar, boot), lockup 160px wide.
- Do not recolor, outline, rotate, crop the glow or rebuild the mark in code. Both are raster masters; vector (SVG) masters and an app icon (squircle mark on `ground`) are still to come.

### 4.2 Color

Brand colors are sampled from the lockup and do not change between themes:

| Token | Hex | Side |
| :--- | :--- | :--- |
| `dom-300` | `#20c7ea` | Dominik: bright cyan, the "O" of the wordmark; accent and focus ring on dark grounds |
| `dom-400` | `#54a4d2` | Dominik: mid blue; secondary fills, the far end of the RAM meter |
| `dom-500` | `#4e82cb` | Dominik: deep blue; the cool end of the brand gradient only |
| `lylah-300` | `#fa904e` | Lylah: warm orange; the `warm` role, the VRAM meter |
| `lylah-400` | `#fa6653` | Lylah: coral; the AI model badge fill |
| `lylah-500` | `#fa4d52` | Lylah: red coral; gradient stop only, never an error color |

Components use **roles**, not raw brand colors. Reach for a role before a brand color:

- **Ground and surfaces:** `ground` (`#0b0f1a` dark, `#eef2f7` light), `surface-1` (panels), `surface-2` (rows inside panels), `surface-3` (hover, meter tracks), `surface-sunken` (search wells, code and SQL blocks, table headers), `scrim` (dims the desktop behind dialogs and the launcher).
- **Edges:** `border` (hairline), `border-strong` (controls, 3:1), `specular` (the 1px top highlight on glass).
- **Text:** `ink`, `ink-muted`, `ink-subtle`. All three hold 4.5:1 on `surface-1` and its hover state in every theme under the wallpaper rule.
- **Interaction:** `accent` (`dom-300` on dark, a deeper teal `#0a7a9c` on Light so white text holds 4.5:1) with `on-accent`, `accent-hover`, `accent-ink` for text, and a 2px `focus-ring` offset 2px on every focusable element.
- **AI:** `warm` (`lylah-300`, a deeper `#9a420e` on Light) marks anything about the local model: the loaded model badge, inference activity, Evict AI VRAM. Cyan means "you", orange means "the model". Never swap them.
- **Status:** `status-ok`, `status-warn`, `status-danger`. Always pair with an icon or word; never color alone.
- **Meters:** `meter-ram` (cyan) and `meter-vram` (orange) differ in lightness as well as hue, so they read apart without color vision.
- **Data types** (Quick Look): `dtype-int`, `dtype-float`, `dtype-string`, `dtype-time`, `dtype-bool`, `dtype-nested`, always shown with the type name in text.

The **brand gradient** runs `dom-300` to `lylah-400` left to right, as in the "OS" of the wordmark. Use it in exactly three places: the wordmark, the lock screen clock underline, and the first-boot progress bar. Never on buttons, panels or backgrounds.

### 4.3 Typography

Two families ship as variable woff2 and are installed system-wide so terminals and Qt pick them up:

- **Inter** for everything: `display` 56/60 800 (lock screen clock, first-boot hero), `title-lg` 28/34 700, `title` 20/26 650, `body` 14/20 400, `body-strong` 14/20 600, `body-sm` 13/18 400, `label` 12/16 550.
- **JetBrains Mono** for code, data and numbers that align: `mono` 13/20 400, `mono-sm` 12/16 500.

Use sentence case everywhere. No tracked uppercase labels, no eyebrows above headings, no decorative rules under headings; the uppercase tracked tagline in the lockup is part of the logo artwork only. Use tabular figures (`font-variant-numeric: tabular-nums`) for any number that updates live.

### 4.4 Space, radius, elevation

A 4px grid: `space-1` 4 through `space-8` 64. The bar and dock float `space-4` (16px) from the screen edge; panels pad `space-4`; dialogs and the launcher pad `space-5`.

Radius grows with the size of the surface:

| Token | Value | Used for |
| :--- | :--- | :--- |
| `radius-xs` | 6px | Chips, keyboard hint caps, schema type badges |
| `radius-sm` | 10px | Buttons, fields, launcher result rows, dock icon tiles |
| `radius-md` | 14px | Cards, notification cards, Hyprland window rounding |
| `radius-lg` | 20px | Floating panels: launcher, Quick Look, polkit dialog, notification center |
| `radius-xl` | 28px | The floating dock |
| `radius-pill` | 999px | Top bar, Compute Pill, toggles, meter bars |

Two shadows: `shadow-panel` for docked chrome (bar, dock, notification cards) and `shadow-overlay` for anything floating over windows (launcher, Quick Look, polkit dialog).

### 4.5 Themes: Glass, Matte, Light

Three themes ship in `tokens.json`. Glass is first and the default. Switching is a token swap only; components never branch on the theme, they read the same variables.

| Theme | When | Surfaces |
| :--- | :--- | :--- |
| Glass | AC power, hardware GPU | 82% navy over a blurred backdrop, with a `specular` top edge |
| Matte | Battery, power-saver, llvmpipe or virtio without virgl; also a user choice | Opaque surfaces, no blur, flat `specular` line, higher-contrast borders |
| Light | User choice for daytime | 90% white glass on a light ground |

- **Blur** is a power budget, not decoration: `blur-chip` 12px, `blur-panel` 24px, `blur-overlay` 40px. All read as 0 in Matte.
- **Battery guard:** on battery, power-saver or a software-rendered VM, the shell switches to Matte automatically (REQ-UI-03). Design every surface so it reads in Matte first.
- **Wallpaper rule:** Glass panel contrast is verified against a backdrop of mid-gray (`#808080`) or darker for Glass, and mid-gray or lighter for Light. The theme compiler rejects a wallpaper whose average luminance under the bar, dock and launcher regions falls outside that range, or forces Matte.

### 4.6 Motion

Durations: 120ms for hover and press, 200ms for panels opening, 280ms for workspace and launcher transitions. Easing: `cubic-bezier(0.2, 0.8, 0.2, 1)` to enter, `cubic-bezier(0.4, 0, 1, 1)` to leave. Panels scale from 0.98 and fade; nothing bounces. When reduced motion is on, every transition becomes an instant cross-fade. On battery, also drop the launcher scale.

### 4.7 Voice and content

Domly talks like a calm senior engineer sitting next to you:

- Plain, exact, short. "Evict AI VRAM", not "Free up some memory".
- Name the thing: file names, model names and byte sizes in mono, exactly as they are on disk.
- Say what happened and what to do next.
- Never blame, never cheer. No exclamation marks in system text.
- No em dashes or en dashes. Use periods, colons, commas or semicolons.
- Security prompts state the action, the target and the exact change, then ask.

| Do | Don't |
| :--- | :--- |
| Qwen3 8B loaded locally, 5.1 GB VRAM | Your AI is ready! |
| Theme applied to 7 apps. Neovim reloads on next start. | Success! |
| os-mcp-server wants to change /etc/hypr/rules.lua | An app needs your permission |

### 4.8 Iconography

Line icons at 16px and 20px on a 24 grid, 1.5px stroke, round caps and joins, drawn in `ink` or `ink-muted`. The stroke weight and node dots echo the wireframe mark. Domly does not ship an icon set yet; Lucide (ISC license) matches this spec and is the suggested source. App tiles in the dock use the app's own icon on a `surface-2` tile at `radius-sm`.

### 4.9 Components

The design system covers the desktop shell (top bar, Compute Pill, dock, Super+Space launcher, notifications, OSDs, lock screen, polkit dialog), the Space-bar Quick Look for columnar data, first boot, and the declarative theme files compiled for Quickshell, Hyprland, Foot or Ghostty, Neovim, Harlequin, btop and Chromium (REQ-UI-04):

- **Primitives:** Button, Chip.
- **Shell:** TopBar, ComputePill, Dock, Launcher, Notification.
- **Data:** QuickLook.
- **Security:** PolkitDialog.

Previews are reference HTML built from the same tokens and classes (`dm-` prefix); the QML is the source of truth for behavior.

---

## 5. Subsystem Nomenclature

To maintain unified branding across the operating system, all core tools and interfaces use the **Domly** namespace:

| Component | Technical Name | Brand Identity | Role |
| :--- | :--- | :--- | :--- |
| **Control Plane CLI** | `domlyctl` | *The Orchestrator* | Themes, snapshots, GPU claims, secrets, and pod management. |
| **Inference Proxy** | `domly-ai` | *The Supervisor* | Socket-activated, lazy-loaded local GGUF controller. |
| **Quick Look Inspector** | `Domly Lens` | *The Crystal Glass* | Sub-second Space-bar preview of Parquet, DuckDB, and Iceberg. |
| **Data Workspace Config** | `.domly.toml` | *The Manifest* | Per-project lockfile for environments, secrets, and local pods. |
| **MCP Security Firewall** | `DomGate` | *The Guardian* | Schema-Only MCP protection guarding against raw PII leaks. |
| **Analytical Pods** | `Domly Pods` | *The Containers* | Rootless Podman stacks for Postgres, MinIO, and Lakehouses. |

---

## 6. ASCII Brand Identity

This ASCII art is embedded in the default terminal greeting (`/etc/motd`), `fastfetch`, and `domlyctl` startup headers:

```text
 ____     ___     __  __    _       _   _    ___     ____
|  _ \    / _ \   |  \/  |  | |      \ \ / /   / _ \   / ___|
| | | |  | | | |  | |\/| |  | |       \ V /   | | | |  \___ \
| |_| |  | |_| |  | |  | |  | |___     | |    | |_| |   ___) |
|____/    \___/   |_|  |_|  |_____|    |_|     \___/   |____/

           Data & On-device Models, Locally Yours
           Debian 13 Trixie  •  Hybrid Rust & QML
```
