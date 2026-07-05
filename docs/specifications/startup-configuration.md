# Startup Configuration

Status: Implemented.

This specification defines the implemented startup configuration behavior for
selecting the launcher app directory and initial window mode through a
configuration file.

## Objective

Allow users to choose startup behavior without adding direct command-line
options for each setting. The command line selects a configuration file, and the
configuration file selects the launcher app directory and initial window mode.

The default startup behavior must remain unchanged when no configuration file
is provided.

## Scope

In scope:

- One startup command-line option for a configuration file path.
- Loading startup configuration from a local JSON file.
- Configuring the launcher app directory through the configuration file.
- Configuring whether the native window starts in fullscreen mode.
- Keeping the existing default launcher app directory when no configuration file
  is provided.
- Keeping windowed mode when no configuration file is provided or when
  `fullscreen` is omitted.
- Resolving relative `apps_dir` values relative to the configuration file's
  parent directory.
- Focused tests for argument parsing, configuration loading, path resolution,
  defaults, and app startup behavior.

Out of scope:

- A direct command-line option for the launcher app directory.
- Multiple configuration files.
- Multiple launcher app directories.
- Persistent user preferences or automatic config file creation.
- Environment variable configuration.
- TOML, YAML, or other configuration formats.
- Runtime reloading after startup.
- Executing launcher app `command` values.

## Command-Line Interface

The application accepts an optional `--config` option:

```bash
system-control-center --config path/to/config.json
```

The `--config` option requires exactly one path argument. The path may be
absolute or relative to the process working directory.

Startup behavior:

- If `--config` is omitted, use the built-in default configuration.
- If `--config <path>` is provided, read startup configuration from `<path>`.
- Unknown arguments are startup errors.
- A missing value after `--config` is a startup error.
- Providing `--config` more than once is a startup error.

No command-line option may directly override `apps_dir`. This keeps launcher
directory selection centralized in the configuration file.

## Configuration File

The configuration file is JSON.

Example:

```json
{
  "apps_dir": "apps",
  "fullscreen": false
}
```

Fields:

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `apps_dir` | string | No | Launcher app directory. |
| `fullscreen` | boolean | No | Whether the native window starts in fullscreen mode. |

Unknown fields are allowed and ignored for forward compatibility.

Defaulting rules:

- If no configuration file is provided, `apps_dir` defaults to
  `DEFAULT_LAUNCHER_APPS_DIR`.
- If a configuration file is provided but omits `apps_dir`, `apps_dir` defaults
  to `DEFAULT_LAUNCHER_APPS_DIR`.
- An empty or whitespace-only `apps_dir` value is invalid.
- If no configuration file is provided, `fullscreen` defaults to `false`.
- If a configuration file is provided but omits `fullscreen`, `fullscreen`
  defaults to `false`.

## Path Resolution

Path resolution must be deterministic and testable.

- Absolute `apps_dir` values are used as-is.
- Relative `apps_dir` values from a configuration file are resolved relative to
  the configuration file's parent directory.
- If the configuration file path has no parent, relative `apps_dir` values are
  resolved relative to the process working directory.
- The default `apps_dir` used when no configuration file is provided remains
  `apps`, relative to the process working directory.

Examples:

| Config path | `apps_dir` value | Resolved launcher directory |
| --- | --- | --- |
| `config/system-control-center.json` | `apps` | `config/apps` |
| `/etc/scc/config.json` | `../apps` | `/etc/apps` |
| omitted | omitted | `apps` |

The implementation does not need to canonicalize paths. Nonexistent launcher
directories remain valid inputs to the launcher loader and produce an empty app
list.

## Startup Flow

Startup must follow this order:

1. Parse startup arguments.
2. Load configuration from the selected configuration file, or construct the
   default configuration if no file is selected.
3. Resolve the launcher app directory.
4. Load launcher items from the resolved launcher app directory.
5. Build native `eframe` options from the configured initial window mode.
6. Install fonts and start the native `eframe` app.

`SystemControlCenterApp::new()` remains available and keeps the current default
behavior. `SystemControlCenterApp::new_with_launcher_apps_dir()` allows tests
and startup code to pass an explicit launcher app directory.

## Error Handling

Configuration and argument errors are startup errors and should be reported to
standard error by the binary.

Startup errors include:

- Unknown command-line arguments.
- Missing `--config` value.
- Duplicate `--config` options.
- Configuration file read failure.
- Invalid configuration JSON.
- Empty or whitespace-only `apps_dir`.
- Resolved `apps_dir` exists but is not a directory.
- Launcher app directory cannot be read.

Non-errors:

- No configuration file is provided.
- The resolved launcher app directory does not exist.
- The resolved launcher app directory exists and is empty.
- Individual invalid launcher app JSON files exist beside valid launcher app
  files.

Invalid launcher app JSON files continue to be skipped by launcher discovery so
valid launcher apps can still appear.

Error messages must avoid logging JSON contents, command contents, personal
data, or authentication data.

## Compatibility

Existing behavior must be preserved when no startup configuration file is
provided:

- The launcher app directory remains `apps`.
- The native window starts in windowed mode.
- Missing `apps` still produces an empty launcher list.
- Existing launcher app JSON parsing, sorting, defaults, and UI behavior remain
  unchanged.
- Existing public APIs are extended without removing the default constructor or
  launcher discovery helpers.

## Acceptance Criteria

- Given no startup arguments, when the app starts, then launcher apps are loaded
  from the default `apps` directory.
- Given `--config config/system-control-center.json` and the file contains
  `"apps_dir": "apps"`, when the app starts, then launcher apps are loaded from
  `config/apps`.
- Given `--config /tmp/scc.json` and the file contains an absolute `apps_dir`,
  when the app starts, then launcher apps are loaded from that absolute
  directory.
- Given a configuration file omits `apps_dir`, when it is loaded, then the
  launcher app directory defaults to `apps` relative to the configuration
  file's parent directory.
- Given a configuration file contains an empty `apps_dir`, when it is loaded,
  then startup fails with a configuration error.
- Given no startup arguments, when native options are built, then fullscreen is
  disabled.
- Given a configuration file omits `fullscreen`, when it is loaded, then
  fullscreen defaults to `false`.
- Given a configuration file contains `"fullscreen": true`, when native options
  are built, then fullscreen is enabled.
- Given `--config` is provided without a path, when arguments are parsed, then
  startup fails with an argument error.
- Given `--config` is provided more than once, when arguments are parsed, then
  startup fails with an argument error.
- Given an unknown command-line argument is provided, when arguments are parsed,
  then startup fails with an argument error.
- Given the resolved launcher app directory does not exist, when launcher apps
  are loaded, then startup continues with an empty launcher list.
- Given the resolved launcher app directory exists but is not a directory, when
  launcher apps are loaded, then startup fails.
- Given valid and invalid launcher app JSON files exist in the resolved launcher
  app directory, when launcher apps are loaded, then valid launcher apps are
  shown and invalid app files are skipped.

## Implementation Handoff

Implemented code areas:

- `src/config.rs`: parses startup arguments, loads JSON configuration, applies
  defaults, resolves `apps_dir`, and stores the initial fullscreen mode.
- `src/main.rs`: reports startup errors and passes the resolved launcher app
  directory into app construction and the initial window mode into native
  options.
- `src/app.rs`: provides explicit launcher app directory construction while
  preserving `SystemControlCenterApp::new()`.
- `src/launcher/`: separates launcher model, storage, layout, and view behavior.
- `src/lib.rs`: exposes configuration and startup parsing APIs for tests and
  downstream callers.
- `tests/smoke.rs`: covers public startup-adjacent application constants and
  initial app behavior.
- Unit tests in `src/config.rs` and `src/app.rs`: cover focused startup
  configuration behavior.

Use the standard validation commands before changing this behavior:

```bash
vorbere run check
vorbere run test
vorbere run build
```

## Risks

- Resolving relative paths from the configuration file location may surprise
  users who expect process-working-directory behavior, but it makes portable
  config directories easier and reduces hidden coupling to the launch context.
- Treating a non-directory `apps_dir` as a startup error may make configuration
  mistakes more visible, but it changes the startup path from the current
  resilient UI constructor behavior.
- Adding hand-written argument parsing keeps dependencies small, but future CLI
  growth may justify adopting a dedicated parser.
