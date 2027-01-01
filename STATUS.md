# SigmaOS-popsicle — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-25 · **License:** `GPL-3.0-or-later` · **Maturity:** `Implemented`

## 1. Current Working Status

- **Description:** SigmaOS multi-drive parallel USB image flasher with SHA-256 verification
- **Category / Domain:** `system` (CLI Utilities, Coreutils, Developer Tools & Libraries)
- **Primary Language:** `Rust` · **Source Files:** 2 (311 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** `popsicle`, `usb-flasher`, `multi-drive-flash`
- **Depends On:** `SigmaOS-live-build`

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-popsicle-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** GNU/BSD coreutils, ripgrep/fd (zero-alloc streaming), git/Jujutsu, cargo-nextest, POSIX/SUSv4.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Add udev removable-drive discovery and GTK4 multi-progress UI
- **Test evidence:** cargo test --offline (2 AAA integration tests: multi-target SHA-256 verified dry-run/apply flashing, checksum mismatch & traversal guards)
- Declared next milestone: Add udev removable-drive discovery and GTK4 multi-progress UI
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
