# Interface

`system-control-center` currently presents a launcher-style desktop control
center. It is an implemented UI shell for system control categories; individual
category panels are not implemented yet.

## Main Window

The native window title is `System Control Center`. At startup, the app shows:

- The heading `System Control Center`.
- The status text `System control center is running.`
- A launcher grid of system control categories.
- A confirmation message showing whether a control action has been confirmed.

## Launcher Grid

The launcher grid contains these categories:

| Category | Short label |
| --- | --- |
| Settings | SET |
| Network | NET |
| Power | PWR |
| Display | DSP |
| Storage | DSK |
| Security | SEC |
| Audio | AUD |
| Updates | UPD |

Each tile has a fixed icon area, text label, hover text, and click target.
Clicking any tile records one confirmed control action. The app does not yet
open category-specific screens.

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

The launcher grid uses between one and six columns based on available width.
The display area reserves side padding before constraining content width, which
keeps the launcher centered on small and large displays.
