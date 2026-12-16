# CLAUDE.md — vitrove

## Project Overview

Vitrove is a desktop app that shows how this machine is used: CPU, memory,
disk and GPU. It lives in the system tray. A left click on the icon opens
or hides a popup beside it, a right click opens a menu with Show and Quit,
and the icon's tooltip gives the current CPU, memory and GPU use. The popup
has one row per resource with pie charts of its current use; a click on a
row opens it to show a chart of the last 5 minutes and the programs using
it most. A click in another window, Escape, or the mouse leaving the
popup for half a second hides it (a click on the KDE panel moves no focus, so
only the last one works there).

The app runs through XWayland (`src-tauri/src/main.rs`): under Wayland an
app can neither place its window beside the tray icon nor keep it off the
taskbar. The popup sizes itself to its content (`window::fit`).

## Stack

- **Backend**: Rust + Tauri 2 (`src-tauri/`). Reads the machine once a
  second on its own thread (`src-tauri/src/sampler.rs`): `sysinfo` for CPU,
  memory, processes and filesystems, `/proc/diskstats` for disk rates and
  busy time, and
  NVIDIA's NVML library (`nvml-wrapper`) for the GPU and each program's use
  of it.
- **Tray**: `ksni` (the freedesktop StatusNotifierItem protocol), not
  Tauri's tray: on Linux Tauri's tray reports no clicks, so a left click
  could only open a menu.
- **Frontend**: SvelteKit (static SPA) in `src/`, pnpm via corepack. Charts
  are plain SVG, with no chart library.
- **Target**: Linux (Fedora, KDE) first.

## Commands

```bash
corepack pnpm install                 # frontend deps
corepack pnpm tauri dev               # run the app (Vite on port 5218)
corepack pnpm check                   # svelte-check
corepack pnpm test                    # vitest (src/**/*.test.ts)
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo audit --file src-tauri/Cargo.lock   # from the repo root; config in .cargo/audit.toml
scripts/install-desktop-entry.sh      # build, add to the app menu, start at login
```

## Conventions

- **pnpm, never npm.** Commit `pnpm-lock.yaml` and `src-tauri/Cargo.lock`.
- **Work numbers out in pure functions** with unit tests (see
  `src-tauri/src/programs.rs`, `src-tauri/src/diskstats.rs`,
  `src/lib/view.ts`); the part that reads the system stays thin.
- **The window's types are generated.** The structs a command returns
  derive `ts_rs::TS` under `cfg_attr(test, …)`; `cargo test` writes them to
  `src/lib/bindings/`. Run it after changing one of those structs and
  commit the files it rewrites. Do not edit them by hand.
- **No style attributes.** The CSP blocks them, so a colour or a length
  that changes goes in an SVG attribute or a class (see
  `src/lib/Chart.svelte`).
- **The history has a fixed size** (`history::LEN`): the app runs for days.
- **Versioning**: semver in `package.json` and `src-tauri/Cargo.toml`, kept
  equal, with a `changelog.md` entry per bump.
