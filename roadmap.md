# vitrove Roadmap

The standing direction for development sessions. `backlog.md` holds the
*items*; this file holds the *ordering, gates, and invariants* that decide
which items to pick and which to refuse. Consult it **before selecting work**.

**Maintenance:** update when a direction-level decision lands, when a gate
clears, or when a phase completes. Keep it short — ordering and gates only;
rationale lives in the docs or ADRs it cites.

## Current phase: first version

1. **Check v0.1.0 by hand**: the tray icon, its clicks and tooltip, and the
   window's four sections (the `[manual]` item in `backlog.md`, 2026.12.15).
2. **A better icon**: the owner kept the first draft for now and asked for
   it to be improved later (backlog, 2026.12.15).

## Standing invariants (apply to every session)

- **This machine only.** Decided by the owner on 2026-12-15: CPU, memory,
  disk and GPU use here, and which programs use them.
- **Tauri 2 + SvelteKit, pnpm via corepack.** Decided by the owner on
  2026-12-15.
- **A left click on the tray icon opens the window, not a menu.** Asked by
  the owner on 2026-12-15 ("instead of a context menu, it should show a
  little app with plots").

## What NOT to do (recent refuted directions)

- **Tauri's own tray icon.** On Linux it reports no clicks, so a left click
  can only open its menu (Tauri 2 `TrayIconEvent` docs, checked
  2026-12-15). The tray is drawn with `ksni` instead.
