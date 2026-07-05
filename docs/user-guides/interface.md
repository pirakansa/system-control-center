# Interface

`system-control-center` currently presents a launcher-style desktop control
center. It is an implemented UI shell for locally described launcher apps;
individual app panels are not implemented yet.

## Main Window

The native window title is `System Control Center`. At startup, the app shows:

- The heading `System Control Center`.
- The status text `System control center is running.`
- A launcher grid of apps loaded from local JSON files.
- A confirmation message showing whether a control action has been confirmed.

## Startup Configuration

By default, the launcher grid loads apps from JSON files in the `apps`
directory relative to the process working directory. To choose a different
directory, use a startup configuration file:

```bash
system-control-center --config config/system-control-center.json
```

For example:

```json
{
  "apps_dir": "apps",
  "fullscreen": false
}
```

Relative `apps_dir` values are resolved relative to the configuration file's
parent directory. Set `fullscreen` to `true` to start the native window in
fullscreen mode; omitted `fullscreen` values default to `false`. See
[Launcher apps](launcher-apps.md) for the practical setup flow and the
[startup configuration reference](../specifications/startup-configuration.md)
for the exact startup contract.

## Launcher Grid

The launcher grid loads apps from JSON files in the configured app directory.
If that directory does not exist, the launcher starts with no app tiles.

Each app JSON file requires a `label` and may provide `short_label`, `color`,
and `command` fields. The first implementation parses `command` but does not
execute it.

For example, create `apps/network.json`:

```json
{
  "label": "Network",
  "short_label": "NET",
  "color": [0, 150, 136],
  "command": "system-control-network"
}
```

Only `label` is required. See [Launcher apps](launcher-apps.md) for the setup
flow and the
[launcher app discovery reference](../specifications/launcher-app-discovery.md)
for the full schema, defaults, ordering, and error handling behavior.

Each tile has a fixed icon area, text label, and click target.
Clicking any tile records one confirmed control action. The app does not yet
open app-specific screens or run external commands.

## Confirmation Text

The confirmation text starts as:

```text
No control action has been confirmed yet.
```

After one tile click, it becomes:

```text
Control action confirmed 1 time.
```

After additional clicks, the count is pluralized:

```text
Control action confirmed 2 times.
```

## Responsive Layout

The app classifies the viewport by the physical short side:

| Short side | Size class | UI scale |
| --- | --- | --- |
| `<= 720px` | Small | `0.7` |
| `<= 1440px` | Medium | `1.0` |
| `> 1440px` | Large | `1.8` |

The launcher grid uses between one and five columns based on available width.
The display area reserves side padding before constraining content width, which
keeps the launcher centered on small and large displays.
