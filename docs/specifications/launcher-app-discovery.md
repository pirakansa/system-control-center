# Launcher App Discovery

Status: Implemented.

This specification defines the implemented behavior for loading launcher apps
from JSON files in one configured directory.

## Objective

The launcher displays apps described by local JSON files stored directly inside
one configured directory. Missing directories are treated as empty launcher
sources.

## Scope

In scope:

- Discover launcher apps from one directory.
- Parse one JSON file per launcher app.
- Render discovered apps in the existing launcher grid.
- Treat a missing app directory as an empty app list.
- Keep launcher layout behavior unchanged.
- Add focused tests for discovery, parsing, ordering, and empty states.

Out of scope for the first implementation:

- Launching external processes when a tile is clicked.
- Recursive directory scanning.
- Reading operating system `.desktop` files.
- Downloading app metadata or icons.
- Persistent user customization.
- Multiple launcher directories.

## App Directory

The implementation uses one app directory as the launcher source.

The default source path is `apps`, exposed through
`DEFAULT_LAUNCHER_APPS_DIR` and `default_launcher_apps_dir()`. Native startup
can use a different source path from startup configuration. See
[Startup configuration](startup-configuration.md).

Directory handling rules:

- If the directory exists, read only its direct child files.
- If the directory does not exist, return an empty app list.
- If the path exists but is not a directory, return an error.
- Do not create the directory automatically.
- Do not read files recursively.

## JSON File Selection

Discovery must consider only direct child files whose extension is `.json`.
Other files must be ignored.

JSON files are parsed independently. One invalid app file does not prevent
valid app files from being discovered.

The UI path uses a resilient result:

- Valid app files are shown.
- Invalid app files are skipped.
- A warning or load diagnostic may be stored for future display.

Tests cover the pure discovery and parsing functions directly, including
invalid input behavior.

## JSON Schema

Each JSON file describes one launcher app.

Required fields:

| Field | Type | Description |
| --- | --- | --- |
| `label` | string | Full user-visible app label. |

Optional fields:

| Field | Type | Description |
| --- | --- | --- |
| `short_label` | string | Short label rendered inside the tile icon. |
| `color` | array of three integers | RGB icon color, each value from `0` to `255`. |
| `command` | string | Future launch command. Parsed but not executed in the first implementation. |

Example:

```json
{
  "label": "Network",
  "short_label": "NET",
  "color": [0, 150, 136],
  "command": "system-control-network"
}
```

Validation rules:

- `label` must be non-empty after trimming whitespace.
- `short_label`, when present, must be non-empty after trimming whitespace.
- `color`, when present, must contain exactly three integer values in the RGB
  range.
- `command`, when present, must be parsed as plain text only and must not be
  executed by this feature.
- Unknown fields are allowed and ignored for forward compatibility.

Defaulting rules:

- If `short_label` is missing, derive it from `label`.
- If `color` is missing, use the stable default color `39, 124, 236`.

Short label derivation:

- Use the first character of up to the first three whitespace-separated words.
- Convert ASCII letters to uppercase.
- If the label contains only one word, use the first three characters.
- If derivation produces an empty value, reject the app file.

## Ordering

Discovered apps must be sorted deterministically before rendering.

Sort order:

1. Case-insensitive `label`.
2. Source file name.

This keeps the launcher stable across filesystems whose directory iteration
order differs.

## Launcher Item Model

`LauncherItem` is owned data rather than static borrowed data.

The model includes:

- `label`
- `short_label`
- `color`
- Optional `command`
- Source path or file name for diagnostics and deterministic tie-breaking

The launcher layout uses the shared tile dimensions, icon size, grid gap, and
column calculation from the launcher layout module.

## UI Behavior

The launcher grid renders the discovered app list instead of a static list.

Empty state:

- If no valid apps are available, the launcher should render no app tiles.
- Existing surrounding UI may remain visible.
- No additional empty message is rendered.

Click behavior for the first implementation:

- Clicking a discovered app tile keeps the current confirmation-count behavior.
- The parsed `command` field is not executed.

## Error Handling

Discovery functions make filesystem and parsing outcomes testable.

Expected outcomes:

- Missing directory: success with an empty list.
- Empty directory: success with an empty list.
- Non-directory source path: error.
- Unreadable directory: error.
- Invalid JSON file: skipped by the resilient UI loading path.
- Invalid app schema: skipped by the resilient UI loading path.

The implementation should avoid logging personal or authentication data from
paths, commands, or JSON content.

## Acceptance Criteria

- Given the configured app directory does not exist, when launcher apps are
  loaded, then the result is an empty list and app startup can continue.
- Given the configured app directory is empty, when launcher apps are loaded,
  then the result is an empty list.
- Given the configured app directory contains valid JSON app files, when
  launcher apps are loaded, then each valid file appears as one launcher item.
- Given a JSON app file omits `short_label`, when it is loaded, then a stable
  short label is derived from `label`.
- Given a JSON app file omits `color`, when it is loaded, then a stable default
  color is used.
- Given multiple valid app files are present, when they are loaded, then they
  are sorted by case-insensitive label and then source file name.
- Given invalid JSON files are present beside valid files, when the UI loads
  launcher apps, then valid apps are still shown.
- Given a discovered app tile is clicked, when the first implementation handles
  the click, then the existing confirmation count increments and no external
  command is executed.
- Given launcher layout functions are used, when the app list changes, then
  shared tile sizing, icon sizing, grid gaps, and column calculations are used.

## Risks

- Skipping invalid files may hide configuration mistakes until diagnostics are
  surfaced in the UI.
- Future command execution will need separate security review and tests.
- Derived short labels may be poor for some languages; explicit `short_label`
  remains the escape hatch.
