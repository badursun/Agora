# ADR-0183: Transfer terminal state at a clean holder handoff

Status: Proposed
Date: 2026-12-14

## Context

Issue #1287 extends the quiet-screen case of ADR-0079 decision 4 to mouse tracking. The current private holder link only returns buffered output.

## Decision requested

Negotiate a private holder-link extension. Mark a byte boundary per held run, drain up to it, and buffer subsequent bytes in the holder. Transfer a bounded, versioned VT snapshot in chunks, with run identity, dimensions, boundary, length and integrity check. Include both screens, cursor, scroll region, styles, modes and pending parser state. Acknowledge only a complete snapshot. Restore before replaying the suffix exactly once. Discard on release or a different run.
Keep the existing redraw path on old holders, timeout, overflow, crash, mismatch or decoding failure. No terminal bytes go to the hub or event store.

## Consequences and checks

Requires a backend snapshot interface and private frame fixtures. Measure shutdown time and peak memory with 50 panes. Test split escapes, resize, quiet shells, alternate screen and mouse reports across clean restarts on Unix and Windows.
