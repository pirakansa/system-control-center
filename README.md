# system-control-center

`system-control-center` is a small desktop control center built with
`egui`/`eframe`. The current app presents a launcher-style grid from local JSON
app definitions and embeds Noto Sans CJK JP so Japanese UI text can render
consistently.

## Setup

- Rust stable, or the VS Code Dev Container / GitHub Codespaces setup.
- `vorbere` for task shortcuts.
- Linux desktop builds need the native GUI packages listed in
  `.devcontainer/Dockerfile`.

Build the project once after cloning. This also fetches the required local font
asset when it is missing:

```bash
vorbere run build
```

## Common Commands

- Run: `vorbere run run`
- Test: `vorbere run test`
- Check: `vorbere run check`
- Build: `vorbere run build`

## Quick Start

```bash
vorbere run run
```

## Documentation

- [Documentation index](docs/README.md)
- [Getting started](docs/user-guides/getting-started.md)
- [Interface guide](docs/user-guides/interface.md)
- [Launcher apps guide](docs/user-guides/launcher-apps.md)
- [Application behavior reference](docs/specifications/application-behavior.md)
- [Launcher app discovery reference](docs/specifications/launcher-app-discovery.md)
- [Launcher app starting reference](docs/specifications/app-launching.md)
- [Startup configuration reference](docs/specifications/startup-configuration.md)
- [Development tasks reference](docs/specifications/development-tasks.md)
