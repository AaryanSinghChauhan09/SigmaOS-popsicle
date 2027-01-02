# SigmaOS-popsicle

SigmaOS multi-drive parallel USB image flasher with SHA-256 verification

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `popsicle`, `usb-flasher`, `multi-drive-flash`
- **Depends on:** `SigmaOS-live-build`
- **Test evidence:** `cargo test --offline (2 AAA integration tests: multi-target SHA-256 verified dry-run/apply flashing, checksum mismatch & traversal guards)`
- **Next milestone:** Add udev removable-drive discovery and GTK4 multi-progress UI

## Overview

SigmaOS multi-drive parallel USB image flasher (`sigmaos-popsicle`).

## Capabilities

- **Multi-Target Flashing (`flash`):** Verifies source image SHA-256 digests before flashing to multiple targets, syncs and re-reads written images to confirm integrity, rejects `..` path traversal, defaults to `--dry-run`, and supports `--apply` and `--json`.

## Verification

```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Depends on

- [SigmaOS-live-build](https://github.com/AaryanSinghChauhan09/SigmaOS-live-build) — declared dependency

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-popsicle)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
