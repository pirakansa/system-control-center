# Interface

`system-control-center` currently presents a launcher-style desktop control
center. It is an implemented UI shell for locally described launcher apps;
individual app panels are not implemented yet.

## Main Window

The native window title is `System Control Center`. At startup, the app shows:

- The heading `System Control Center`.
- The status text `System control center is running.`
- A launcher grid of apps loaded from local JSON files.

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

Each app is defined by `<apps-dir>/<id>/launcher.json`. The JSON requires an
explicit `id` and `label`, and may provide `short_label`, `color`, and
`auto_start`.

For example, create `apps/network/launcher.json`:

```json
{
  "id": "network",
  "label": "Network",
  "short_label": "NET",
  "color": [0, 150, 136],
  "auto_start": false
}
```

The directory name must match `id`. See [Launcher apps](launcher-apps.md) for the setup
flow and the
[launcher app discovery reference](../specifications/launcher-app-discovery.md)
for the full schema, defaults, ordering, and error handling behavior.

Each tile has a fixed icon area, text label, and click target.
Clicking a tile requests its fixed systemd template unit on a background worker.
The tile displays `Starting`, `Started`, or a classified failure message.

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
