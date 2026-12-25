# SigmaOS-popsicle Wiki

`SigmaOS-popsicle` is the SigmaOS multi-drive USB image flasher (`sigmaos-popsicle`).

## Implemented Features

- `flash`: Verifies SHA-256 digests, writes and re-verifies multiple targets (`--dry-run` default, `--apply`, `--json`).

## Verification

- `cargo fmt --check`
- `cargo clippy --offline --all-targets -- -D warnings`
- `cargo test --offline` (`2/2` AAA integration tests passing)
