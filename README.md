# system-control-center

This repository contains a small desktop system control center built with `egui`/`eframe`.
It currently shows an Android-style app launcher grid for system control categories.
The build fetches Noto Sans CJK JP locally so Japanese UI text can render consistently.

## Setup

- Rust stable
- `vorbere` for task shortcuts
- Linux desktop builds need the native GUI packages listed in `.devcontainer/Dockerfile`
- Linux arm64 release builds need `aarch64-linux-gnu-gcc`; the devcontainer installs it

Build the project once after cloning:

```bash
vorbere run build
```

## Common Commands

- Run: `vorbere run run`
- Test: `vorbere run test`
- Check: `vorbere run check`
- Release archives: `vorbere run release`

## Project Structure

- `src/lib.rs`: egui application state and UI
- `src/main.rs`: native eframe startup
- `src/assets/`: local GUI assets fetched by development tasks
- `tests/`: smoke tests for public app state
- `vorbere.yaml`: local development tasks

## Quick Start

```bash
vorbere run run
```
