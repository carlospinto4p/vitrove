# vitrove Backlog

### 2026.12.15 (v0.1.0)

- [ ] **[manual]** Check v0.2.0 on the desktop. Run
  `scripts/install-desktop-entry.sh`, then open Vitrove from the app menu.
  A pass: the chip icon is in the tray; a left click opens the popup beside
  it, with no frame and no taskbar entry, and a second click hides it; a
  click elsewhere or Escape hides it too; the four rows show their pies
  within a few seconds, and a click on a row opens its chart and programs
  and the popup grows to fit; a right click on the icon shows Show Vitrove
  and Quit; the tooltip shows CPU, memory and GPU use. The off-screen
  screenshots have no tray and no X11. The owner saw the popup draw and
  open just above the tray icon on 2026-12-16 (v0.2.2); still to check: it
  does not cover the panel; started from the app menu it opens in the
  bottom-right corner; a drag (Alt+drag) puts it straight back. Moving
  the mouse off it hides it (owner, 2026-12-16, after one second); the
  half-second wait of v0.2.4 is still to try.
- [ ] Improve the icon. The owner kept the first draft (a chip with a
  green heartbeat line, `src-tauri/icons/app-icon.svg`) on 2026-12-15 and
  asked for a better one later. The tray PNGs and the app-menu sizes are
  made from that SVG with `corepack pnpm tauri icon <1024px png>`, plus
  `64x64.png` by hand (the tray uses `32x32.png` and `64x64.png`).
- [ ] Measure what Vitrove itself costs. The debug build used about 1% of
  all cores (about 16% of one core) in an off-screen run on 2026-12-15;
  read the release build's figure with `top -p <pid>` over a
  minute. If it is high, the per-process read once a second
  (`src-tauri/src/sampler.rs`, `refresh_processes_specifics`) is the first
  suspect.
- [ ] Count a program's memory once. The memory list adds up each
  process's resident memory, so memory shared between a program's
  processes is counted once per process: a browser with 44 processes
  showed 13 GiB while the whole machine used 15 GiB. The kernel's
  `/proc/<pid>/smaps_rollup` gives each process's proportional share
  (`Pss`), which adds up correctly, but costs more to read; measure it
  first.
- [ ] Name script processes after their script. Every Python program is
  listed as `python3`, every Node one as `node` (`program_name` in
  `src-tauri/src/programs.rs` uses the program file's name).
