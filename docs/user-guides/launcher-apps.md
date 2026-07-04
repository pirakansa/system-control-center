# Launcher Apps

This guide explains how to populate the launcher grid with local JSON app
definitions.

## Default App Directory

By default, startup loads launcher app files from `apps` relative to the
process working directory.

If the directory does not exist, the app starts with an empty launcher grid. The
directory is not created automatically.

## Add An App

Create one `.json` file per launcher app:

```json
{
  "label": "Network",
  "short_label": "NET",
  "color": [0, 150, 136],
  "command": "system-control-network"
}
```

Only `label` is required. The optional `command` value is parsed and stored for
future use, but the current app does not execute it.

For exact field rules, defaults, sorting, and error behavior, see the
[launcher app discovery reference](../specifications/launcher-app-discovery.md).

## Use A Custom Directory

Create a startup configuration file:

```json
{
  "apps_dir": "apps"
}
```

Then run the binary with:

```bash
system-control-center --config config/system-control-center.json
```

Relative `apps_dir` values are resolved relative to the configuration file's
parent directory. Absolute paths are used as-is.

For full argument parsing and startup error behavior, see the
[startup configuration reference](../specifications/startup-configuration.md).
