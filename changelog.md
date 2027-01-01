## Changelog - vitrove


### v0.2.11 - 1st January 2027

- Updated `zbus` to 5.19.3, for an advisory published on 31st December 2026
  (RUSTSEC-2026-0752): a deadlock could stop a D-Bus service from answering.


### v0.2.10 - 31st December 2026

- Updated the comments and help text of two changelog scripts from their
  shared source. They no longer name other projects, and what they do has
  not changed.
  - `scripts/changelog-add.sh`
  - `.pre-commit-scripts/check_changelog_headers.sh`


### v0.2.9 - 31st December 2026

- Updated `zbus` to 5.19.2 and `zvariant` to 5.15.2, for two advisories
  published on 29th December 2026 (RUSTSEC-2026-0740, RUSTSEC-2026-0741):
  untrusted D-Bus data could use up memory or stop the program.


### v0.2.8 - 29th December 2026

- Added a `prettier` pre-commit check. It formats the frontend files a
  commit changes. When it changes one, the commit stops so the result can
  be staged. `corepack pnpm run format` formats every file.
- Formatted all the frontend code, in the style most of it already had.


### v0.2.7 - 29th December 2026

- Added an `oxlint` pre-commit check. A commit is refused when it
  finds code that is likely wrong in the frontend files it changes.
  `corepack pnpm run lint` checks every file.
- Updated `zbus` to 5.19.1, which fixes RUSTSEC-2026-0724: a malformed
  message could cut the app off from D-Bus.


### v0.2.6 - 26th December 2026

- Removed the `warn-unstaged-claude` pre-commit check and its script. It never
  stopped a commit: pre-commit sets unstaged edits aside before it runs any
  hook.
- Updated the changelog scripts in `.pre-commit-scripts/` and `scripts/`: they
  also read a Godot project's version, and skip crates copied into
  `src-tauri/vendor/`.
- `check_changelog_headers.sh` allows removing one copy of a doubled entry.


### v0.2.5 - 16th December 2026

- **A new icon: a gauge**, in the look Vitrove shares with netrove: a dark
  rounded square, three quarters of a ring outlined in green, and
  netrove's green and light-grey needle (`src-tauri/icons/app-icon.svg`).
  The PNG, ICO and ICNS sizes are made from it with `tauri icon`; the
  tray uses `32x32.png` and `64x64.png`.


### v0.2.4 - 16th December 2026

- **Fixed: moving the mouse off the popup did not hide it.** v0.2.3 watched
  the web page for the mouse leaving, and under XWayland the page never
  heard of it, by `mouseleave` or `mouseout`. The popup's GTK window does
  get it, so `watch_mouse` in `src-tauri/src/window.rs` watches there now,
  and `src/lib/leave.ts` is gone.
- The popup hides half a second after the mouse leaves, not one.
- The app's log says why the popup hid: Escape, or the mouse leaving it.


### v0.2.3 - 16th December 2026

- **The popup hides once the mouse has left it for a second**, unless the
  mouse comes back first (`src/lib/leave.ts`). A click on the KDE panel
  moves no focus, so it left the popup open; this closes it there too.


### v0.2.2 - 16th December 2026

- **Fixed: a tray click opened the popup on the wrong screen.** Under
  XWayland the cursor is only known over the app's own windows, so a click
  on the panel read wherever the cursor last left one. The popup now opens
  at the point KDE sends with the click (`tray_point` in
  `src-tauri/src/window.rs`), and falls back to the cursor only when none
  is sent. Show Vitrove in the menu opens where the icon was last clicked.


### v0.2.1 - 15th December 2026

- **Fixed: the popup was blank.** Under XWayland with an NVIDIA card
  WebKit's DMA-BUF renderer could not make its buffers ("Failed to create
  GBM buffer"). `src-tauri/src/main.rs` now sets
  `WEBKIT_DISABLE_DMABUF_RENDERER=1` along with the switch to XWayland.
- **Fixed: the popup opened in random places.** It was placed at the
  cursor whatever opened it, and the window manager then placed it again
  as it appeared. Now only a click on the tray icon or its menu uses the
  cursor, and that place is kept; any other start opens where the tray
  was last clicked, or else in the main screen's bottom-right corner. The
  popup is put in place again after it appears, and goes straight back if
  it is moved, such as with Alt+drag (`src-tauri/src/window.rs`).


### v0.2.0 - 15th December 2026

- **The window is now a popup beside the tray icon**, with no frame and no
  taskbar entry, always on top. A click elsewhere or Escape hides it, and
  it is as tall as its content. The app runs through XWayland for this
  (`src-tauri/src/main.rs`): under Wayland it could neither place the
  popup nor keep it off the taskbar. Placement, hiding and resizing are in
  `src-tauri/src/window.rs`.
- **One row per resource, with pie charts, closed until clicked.** CPU in
  use; memory used; the disk's time busy and the space used on `/`; the
  GPU's time busy and its memory used. A click on a row opens its chart of
  the last 5 minutes and its programs (`src/lib/Section.svelte`,
  `src/lib/Pie.svelte`).
- The disk's time busy is new: the busiest disk's share of each second,
  from `/proc/diskstats` (`src-tauri/src/diskstats.rs`), kept in the
  history as `disk_busy`.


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
