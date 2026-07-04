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

## App State

`SystemControlCenterApp` stores two pieces of runtime state:

- `button_presses`: the number of launcher tile activations.
- `cursor_primed`: whether the cursor workaround has already run.

New app instances start with `button_presses = 0` and `cursor_primed = false`.

## Launcher Items

The launcher contains eight static items. Each item has a full label, a short
label rendered inside its colored icon, and an RGB color.

| Label | Short label | RGB |
| --- | --- | --- |
| Settings | SET | `39, 124, 236` |
| Network | NET | `0, 150, 136` |
| Power | PWR | `245, 124, 0` |
| Display | DSP | `126, 87, 194` |
| Storage | DSK | `84, 110, 122` |
| Security | SEC | `198, 40, 40` |
| Audio | AUD | `0, 121, 107` |
| Updates | UPD | `67, 160, 71` |

Clicking any launcher item increments `button_presses` by one.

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
