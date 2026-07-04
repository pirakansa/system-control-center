# Application Behavior

This reference documents behavior implemented in `src/lib.rs`, `src/main.rs`,
and `src/fonts.rs`.

## Identity

| Field | Value |
| --- | --- |
| Application ID | `system-control-center` |
| Window title | `System Control Center` |
| Initial window size | `600x400` logical points |
| Renderer | `wgpu` |

Native startup installs the embedded Japanese font, constructs
`SystemControlCenterApp`, and starts `eframe` with the native options above.
Startup accepts an optional `--config <path>` argument. If provided, the app
loads startup configuration from that JSON file before constructing
`SystemControlCenterApp`.

## App State

`SystemControlCenterApp` stores three pieces of runtime state:

- `button_presses`: the number of launcher tile activations.
- `cursor_primed`: whether the cursor workaround has already run.
- `launcher_items`: apps loaded from the launcher app directory.

New app instances start with `button_presses = 0` and `cursor_primed = false`.
`SystemControlCenterApp::new()` loads launcher items from the default launcher
app directory. Startup code uses the configured launcher app directory resolved
from startup configuration.

## Startup Configuration

The command line accepts one startup configuration option:

```bash
system-control-center --config path/to/config.json
```

The configuration file is JSON. It may contain `apps_dir`, a string path to the
launcher app directory:

```json
{
  "apps_dir": "apps"
}
```

If `--config` is omitted, startup uses the default `apps` directory relative to
the process working directory. If a configuration file omits `apps_dir`,
startup uses `apps` relative to the configuration file's parent directory.
Absolute `apps_dir` values are used as-is. Relative `apps_dir` values in a
configuration file are resolved relative to the configuration file's parent
directory.

Unknown command-line arguments, missing `--config` values, duplicate
`--config` options, unreadable configuration files, invalid configuration JSON,
empty `apps_dir` values, non-directory launcher sources, and unreadable
launcher directories are startup errors.

## Launcher Items

The launcher loads items from JSON files in the configured launcher app
directory. If the directory does not exist, the launcher item list is empty and
startup continues.

Each JSON file describes one app. The required field is `label`. Optional
fields are `short_label`, `color`, and `command`. Unknown fields are ignored.
Missing `short_label` values are derived from the label. Missing `color` values
use the default RGB color `39, 124, 236`.

The loader reads only direct child files with the `.json` extension. Invalid
JSON files or invalid app schemas are skipped by the directory loader so valid
apps can still appear. A source path that exists but is not a directory is an
error for the loading API.

Discovered apps are sorted by case-insensitive label and then source file name.
Clicking any launcher item increments `button_presses` by one. The parsed
`command` value is not executed.

## Confirmation Text

Confirmation text is derived from `button_presses`:

| Count | Text |
| --- | --- |
| `0` | `No control action has been confirmed yet.` |
| `1` | `Control action confirmed 1 time.` |
| `n > 1` | `Control action confirmed {n} times.` |

## Responsive Size Classes

The app calculates the physical viewport size by multiplying the logical content
size by the current pixels-per-point value. It then classifies the physical
short side:

| Short side | Class | Scale |
| --- | --- | --- |
| `<= 720px` | `Small` | `0.7` |
| `<= 1440px` | `Medium` | `1.0` |
| `> 1440px` | `Large` | `1.8` |

The selected scale is applied through `egui::Context::set_zoom_factor` when it
differs from the current zoom factor.

## Display Area And Launcher Layout

The display area reserves `24.0` logical points of side padding on each side.
It then constrains content width to the smaller of:

- The padded available width.
- The responsive maximum content width.

Launcher tiles are `96.0 x 112.0` logical points. The horizontal grid gap is
`18.0` logical points. Column count is calculated from available width and
clamped to the range `1..=6`.

## Font Registration

`src/assets/NotoSansCJKjp-Regular.otf` is embedded at compile time. At startup,
the app registers it as `noto_sans_cjk_jp` and places it first in both the
proportional and monospace font families.

## Cursor Priming

When the pointer position becomes known for the first time, the app sets the
cursor icon to `Crosshair` and requests a repaint. This is a workaround for an
X11 cursor initialization issue in unmanaged sessions. The workaround runs once
per app instance.

## Wgpu Texture Limit

The `wgpu` device descriptor uses the adapter's reported
`max_texture_dimension_2d` value. For GL backends, other base limits come from
`downlevel_webgl2_defaults`; otherwise they come from the default `wgpu`
limits.
