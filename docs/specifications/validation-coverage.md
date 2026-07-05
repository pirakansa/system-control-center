# Validation Coverage

This reference lists the behaviors covered by the current test suite. It is not
a substitute for the code; code and passing tests remain the source of truth.

## Unit Tests

`src/lib.rs` covers:

- Parsing startup arguments with no configuration file.
- Parsing `--config <path>`.
- Loading a startup configuration file from `--config <path>`.
- Rejecting missing, duplicate, and unknown startup arguments.
- Loading startup configuration from JSON.
- Resolving relative `apps_dir` values from the configuration file parent.
- Preserving absolute `apps_dir` values.
- Defaulting omitted `apps_dir` values relative to the configuration file
  parent.
- Rejecting empty `apps_dir` values.
- Defaulting omitted `fullscreen` values to windowed mode.
- Loading fullscreen and windowed mode from startup configuration JSON.
- Constructing `SystemControlCenterApp` with an explicit launcher app
  directory.
- Returning an empty launcher list for a missing explicit launcher app
  directory.
- Reporting an error when an explicit launcher app source path is not a
  directory.
- Responsive size classification for landscape, portrait, and ultrawide
  displays.
- Mapping size classes to UI scale constants.
- Preserving the adapter-reported `max_texture_dimension_2d`.
- Parsing launcher app JSON with explicit fields.
- Deriving missing launcher short labels and default colors.
- Rejecting empty launcher labels.
- Rejecting empty launcher short labels.
- Rejecting invalid launcher app JSON during direct parsing.
- Returning an empty launcher list for a missing app directory.
- Returning an empty launcher list for an empty app directory.
- Loading valid launcher JSON files in stable order.
- Sorting matching launcher labels by source file name.
- Skipping invalid launcher JSON files during directory loading.
- Reporting an error when the launcher source path is not a directory.
- Calculating launcher grid columns from available width.
- Calculating launcher grid width from column count.
- Reserving display-area side padding before sizing content.

`src/fonts.rs` covers:

- Registration of the embedded Japanese font ID.
- Placement of the Japanese font first in the proportional and monospace font
  families.

## Integration Smoke Tests

`tests/smoke.rs` covers:

- Public application title and application ID constants.
- Native window title, application ID, and fullscreen mode in `native_options`.
- Initial app state before any confirmed action.
- Confirmation count changes after button presses.
- Cursor priming waits for a known pointer position.
- Cursor priming runs only once after the pointer is known.
- Cursor priming uses a non-default cursor icon.
- Public embedded Japanese font ID.

## Validation Commands

Use these commands before opening a pull request:

```bash
vorbere run check
vorbere run test
vorbere run build
```

Documentation-only changes do not alter runtime behavior, but these commands
remain the project standard for PR readiness.
