# Launcher Apps

## Configure The App Directory

By default, startup reads apps from `apps` relative to the process working
directory. A startup configuration can select another directory:

```json
{
  "apps_dir": "/data/apps"
}
```

Run with `system-control-center --config path/to/config.json`. Relative
`apps_dir` values are resolved from the configuration file's parent directory.

## Add An App

Create a directory whose name exactly matches the app ID, then add
`launcher.json`:

```text
/data/apps/network/launcher.json
```

```json
{
  "id": "network",
  "label": "Network",
  "short_label": "NET",
  "color": [0, 150, 136],
  "auto_start": false
}
```

The ID is required and must contain 1 through 64 lowercase ASCII letters,
digits, `-`, or `_`; the first character cannot be `-` or `_`. Unknown fields
are rejected. The old layout with JSON files directly below `apps_dir` is not
supported.

Set `auto_start` to `true` to request the app once when the control center
starts. Selecting a tile requests the same start manually. The tile displays
starting, successful, or classified failure state.

Normal development builds print the generated unit name instead of connecting
to the system bus. Linux release tasks enable the `systemd-dbus` feature. A
manual production build can enable the same client explicitly:

```bash
cargo build --release --locked --features systemd-dbus
```

## Prepare The Runtime

The control center only sends the systemd request. The target OS must install a
template unit matching the configured app directory and provide the app runtime:

```text
/data/apps/network/
├── launcher.json
├── rootfs.squashfs
├── data/
└── environment
```

`environment` is optional. Do not store passwords, private keys, tokens, or
other secrets in it. `APP_ARGS`, when present, follows systemd environment and
`ExecStart` expansion rules; it is not interpreted by a shell.

The complete schema, start states, failure behavior, and sample template unit
are documented in [Launcher app discovery](../specifications/launcher-app-discovery.md)
and [Launcher app starting](../specifications/app-launching.md).
