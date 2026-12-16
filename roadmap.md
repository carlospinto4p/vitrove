# vitrove Roadmap

The standing direction for development sessions. `backlog.md` holds the
*items*; this file holds the *ordering, gates, and invariants* that decide
which items to pick and which to refuse. Consult it **before selecting work**.

**Maintenance:** update when a direction-level decision lands, when a gate
clears, or when a phase completes. Keep it short — ordering and gates only;
rationale lives in the docs or ADRs it cites.

## Current phase: first version

1. **Check v0.2.0 by hand**: the tray icon, its clicks and tooltip, and the
   popup's four rows (the `[manual]` item in `backlog.md`, 2026.12.15).
2. **A better icon**: done in v0.2.5, a gauge in the "rove" family's look
   (seen at tray size by hand in step 1).

## Standing invariants (apply to every session)

- **This machine only.** Decided by the owner on 2026-12-15: CPU, memory,
  disk and GPU use here, and which programs use them.
- **Tauri 2 + SvelteKit, pnpm via corepack.** Decided by the owner on
  2026-12-15.
- **A left click on the tray icon opens the window, not a menu.** Asked by
  the owner on 2026-12-15 ("instead of a context menu, it should show a
  little app with plots").
- **The window is a popup beside the tray icon, with no taskbar entry**, so
  the app runs through XWayland. Chosen by the owner on 2026-12-15 over a
  framed window under Wayland itself.
- **The popup hides once the mouse has left it for half a second**, so a
  click on the panel closes it too. Chosen by the owner on 2026-12-16 over
  leaving it open on a panel click; half a second, not one, asked the same
  day.
- **The icon shares the "rove" family's look with netrove**: a dark rounded
  square, one shape outlined in green (`#3ddc97`), a green and light-grey
  needle. Asked by the owner on 2026-12-16, who chose the gauge.
- **One row per resource, with pie charts, closed until clicked.** Asked by
  the owner on 2026-12-15. The disk row shows both time busy and space used,
  chosen by the owner the same day.

## What NOT to do (recent refuted directions)

- **Tauri's own tray icon.** On Linux it reports no clicks, so a left click
  can only open its menu (Tauri 2 `TrayIconEvent` docs, checked
  2026-12-15). The tray is drawn with `ksni` instead.
- **Placing the popup, or hiding it from the taskbar, under Wayland
  itself.** GTK 3 ignores both there (tao's `set_skip_taskbar` calls GTK's
  skip-taskbar hint, read in tao 0.38.0 on 2026-12-15; that GTK ignores it
  under Wayland is from recall, unchecked). Hence XWayland.
