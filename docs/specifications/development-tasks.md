# Development Tasks

The project uses `vorbere.yaml` as the task contract for local development and
CI-equivalent validation.

## Assets

```bash
vorbere run assets
```

Ensures `src/assets/NotoSansCJKjp-Regular.otf` exists. If the file is missing,
the task creates `src/assets/` and downloads the font from the configured Noto
CJK URL. If the file already exists, it is left in place.

## Build And Run

| Task | Command | Behavior |
| --- | --- | --- |
| Build | `vorbere run build` | Runs `assets`, then `cargo build`; intended for normal development. |
| CI build | `vorbere run ci-build` | Runs `assets`, then `cargo build --locked`; fails rather than changing `Cargo.lock`. |
| Run | `vorbere run run` | Runs `assets`, then starts the app with `RUST_LOG=debug cargo run`. |

## Formatting And Static Checks

| Task | Command | Behavior |
| --- | --- | --- |
| Format | `vorbere run fmt` | Runs `cargo fmt --all`. |
| Format check | `vorbere run fmt-check` | Runs `cargo fmt --all -- --check`. |
| Clippy | `vorbere run clippy` | Runs `assets`, then `cargo clippy --locked --all-targets --all-features -- -D warnings`. |
| Check | `vorbere run check` | Runs `fmt-check` and `clippy`. |

`check` is the default static analysis entry point.

## Tests

```bash
vorbere run test
```

Runs `check`, then `cargo test --locked --all --all-features`. It does not run
the mutable development build before checking the lock file.

## Vulnerability Scan

```bash
vorbere run vulnerability
```

Runs `cargo audit`. The devcontainer installs `cargo-audit`.

## Release Builds

| Task | Command | Behavior |
| --- | --- | --- |
| Linux x86_64 | `vorbere run linux-x86_64` | Builds `x86_64-unknown-linux-gnu` in release mode with `--locked` and `systemd-dbus`. |
| Linux arm64 | `vorbere run linux-arm64` | Requires `aarch64-linux-gnu-gcc`, then builds `aarch64-unknown-linux-gnu` in release mode with `--locked` and `systemd-dbus`. |
| Release build | `vorbere run release-build` | Builds both Linux release targets. |
| Release archives | `vorbere run release-archives` | Creates compressed archives from both release binaries. |
| Release | `vorbere run release` | Runs `release-archives`. |

The release archives are written to the repository root:

- `system-control-center_linux-x86_64.tar.gz`
- `system-control-center_linux-arm64.tar.gz`

## CI-Equivalent Task

```bash
vorbere run ci
```

Runs the same task chain as local CI preparation: `check`, `test`, and
`ci-build`. All Cargo commands in this chain reject lock-file changes.
