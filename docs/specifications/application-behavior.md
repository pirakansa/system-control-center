# Application Behavior

This reference documents the implemented runtime and UI behavior of the native
desktop app. Startup argument parsing and launcher JSON loading have dedicated
references linked below.

## Identity

| Field | Value |
| --- | --- |
| Application ID | `system-control-center` |
| Window title | `System Control Center` |
| Default initial window size | `640x480` logical points |
| Default initial window mode | Windowed |
| Renderer | `eframe` default |

Native startup installs the embedded Japanese font, constructs
`SystemControlCenterApp`, and starts `eframe` with the native options above.

Startup configuration is documented in
[Startup configuration](startup-configuration.md). Launcher app discovery is
documented in [Launcher app discovery](launcher-app-discovery.md).

## App State

`SystemControlCenterApp` stores launcher definitions and launch runtime state:

- `cursor_primed`: whether the cursor workaround has already run.
- `launcher_entries`: immutable app definitions loaded from the launcher app
  directory, each paired with an app-owned launch state.
- A launch client that is converted into a background FIFO worker only when the
  first manual or automatic request is queued.
- Whether the one-time automatic-start pass has already run.

New app instances start with `cursor_primed = false`.
`SystemControlCenterApp::new()` loads launcher items from the default launcher
app directory. Startup code uses the configured launcher app directory resolved
from startup configuration.

## Launcher Activation

Constructing the app loads definitions but does not create a worker or queue
automatic starts. The first UI update performs the automatic-start pass once,
after native UI creation has succeeded.

The launcher grid renders the loaded launcher entries. Clicking an item queues its
validated ID on the background launch worker. A second click while the app is
`Starting` is ignored. Completed worker results are collected without blocking
the UI and shown on the tile. Configured automatic starts use the same queue
once in display order.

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

Launcher tiles are `118.0 x 132.0` logical points, with a `76.0` logical point
icon. The horizontal grid gap is `18.0` logical points. Column count is
calculated from available width and clamped to the range `1..=5`.

## Font Registration

`src/assets/NotoSansCJKjp-Regular.otf` is embedded at compile time. At startup,
the app registers it as `noto_sans_cjk_jp` and places it first in both the
proportional and monospace font families.

## Cursor Priming

When the pointer position becomes known for the first time, the app sets the
cursor icon to `Crosshair` and requests a repaint. This is a workaround for an
X11 cursor initialization issue in unmanaged sessions. The workaround runs once
per app instance.
