# Getting Started

This guide covers the shortest path from a fresh checkout to a running desktop
window.

## Prerequisites

- Rust stable, or the repository dev container.
- `vorbere`, which provides the task shortcuts used by this project.
- On Linux desktops, the native GUI packages listed in
  `.devcontainer/Dockerfile`.

The dev container installs the Rust toolchain, `rustfmt`, `clippy`, `vorbere`,
`cargo-audit`, and the native packages needed by `eframe`.

## Build Once

Run the build task from the repository root:

```bash
vorbere run build
```

The build depends on the `assets` task. If
`src/assets/NotoSansCJKjp-Regular.otf` is missing, that task downloads the font
from the configured Noto CJK URL before compiling the app.

## Run The App

Start the native desktop app with:

```bash
vorbere run run
```

The run task also depends on `assets`, so a missing local font file is fetched
before the app starts. The binary opens a window titled `System Control Center`.

## Validate Local Changes

Before opening a pull request, run the same checks expected by CI:

```bash
vorbere run check
vorbere run test
vorbere run ci-build
```

`vorbere run ci` is also available as a single task that depends on check, test,
and the reproducible `ci-build`. The regular `build` task remains intended for
development and may update `Cargo.lock` when dependency declarations change.

## Build Release Archives

Create Linux release archives with:

```bash
vorbere run release
```

The release task builds `x86_64-unknown-linux-gnu` and
`aarch64-unknown-linux-gnu` binaries, then writes compressed archives in the
repository root. The arm64 build requires `aarch64-linux-gnu-gcc`; the
devcontainer installs it.
