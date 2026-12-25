# SigmaOS-popsicle

SigmaOS multi-drive parallel USB image flasher (`sigmaos-popsicle`).

## Capabilities

- **Multi-Target Flashing (`flash`):** Verifies source image SHA-256 digests before flashing to multiple targets, syncs and re-reads written images to confirm integrity, rejects `..` path traversal, defaults to `--dry-run`, and supports `--apply` and `--json`.

## Verification

```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```
