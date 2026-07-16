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
- Parsing strict launcher app JSON with an explicit validated ID.
- Deriving missing launcher short labels and default colors.
- Rejecting empty launcher labels.
- Rejecting empty launcher short labels.
- Rejecting invalid launcher app JSON during direct parsing.
- Returning an empty launcher list for a missing app directory.
- Returning an empty launcher list for an empty app directory.
- Rejecting missing IDs, invalid IDs, unknown fields, and directory mismatches.
- Ignoring the removed direct-child JSON layout.
- Loading nested `launcher.json` files in stable order.
- Skipping invalid launcher JSON files during directory loading.
- Reporting an error when the launcher source path is not a directory.
- Calculating launcher grid columns from available width.
- Calculating launcher grid width from column count.
- Reserving display-area side padding before sizing content.
- Building fixed systemd unit names only from validated IDs.
- Processing launch requests sequentially and continuing after a failure.
- Queuing only automatic-start apps in display order, preserving non-selected
  apps as idle, and continuing with later apps after a classified failure.
- Keeping app construction free of worker creation and start requests.
- Running the automatic-start pass only once when explicitly started by the UI.
- Ignoring duplicate manual requests while an app is starting.
- Classifying systemd unit errors, request errors, and job completion results
  without connecting to the system bus.
- Keeping the systemd start mode at `replace` and job timeout at 30 seconds.
- Ignoring unrelated systemd job completions before matching the requested job.
- Handling matching job success, matching job failure, signal decode failure,
  completion stream termination, and timeout with fake streams and timers.

`src/fonts.rs` covers:

- Registration of the embedded Japanese font ID.
- Placement of the Japanese font first in the proportional and monospace font
  families.

## Integration Smoke Tests

`tests/smoke.rs` covers:

- Public application title and application ID constants.
- Native window title, application ID, and fullscreen mode in `native_options`.
- Cursor priming waits for a known pointer position.
- Cursor priming runs only once after the pointer is known.
- Cursor priming uses a non-default cursor icon.
- Public embedded Japanese font ID.

## Validation Commands

Use these commands before opening a pull request:

```bash
vorbere run check
vorbere run test
vorbere run ci-build
```

Documentation-only changes do not alter runtime behavior, but these commands
remain the project standard for PR readiness.
