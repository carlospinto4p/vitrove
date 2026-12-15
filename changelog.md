## Changelog - vitrove


### v0.1.1 - 15th December 2026

- Added `LICENSE`: the MIT licence. `package.json` and
  `src-tauri/Cargo.toml` declare it.


### v0.1.0 - 15th December 2026

- A tray app, built with Tauri 2 and SvelteKit, that shows the machine's
  CPU, memory, disk and GPU use, and which programs use them.
- `src-tauri/src/`:
  - `tray.rs`: the tray icon, drawn with `ksni`. A left click opens or
    hides the window, a right click opens Show Vitrove and Quit, and the
    tooltip gives CPU, memory and GPU use.
  - `sampler.rs`: reads the machine once a second on its own thread, and
    lists each filesystem's space once per device.
  - `history.rs`: the last 5 minutes of readings, in a buffer of fixed
    size.
  - `programs.rs`: processes grouped into programs by their program
    file's name, and the top 6 of each list.
  - `diskstats.rs`: disk read and write rates from `/proc/diskstats`.
  - `gpu.rs`: the NVIDIA GPU and each process's use of it, through NVML.
- `src/`: the window, with a chart and a program list per section, drawn
  in SVG (`lib/Chart.svelte`, `lib/Programs.svelte`, `lib/view.ts`,
  `lib/format.ts`).
- `scripts/install-desktop-entry.sh` (build, add to the app menu, start at
  login), `scripts/rebuild-on-release.sh` (rebuild after a version bump)
  and `scripts/headless-shot.sh` (screenshot the window off-screen).
