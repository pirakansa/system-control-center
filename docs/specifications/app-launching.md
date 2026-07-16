# Launcher App Starting

Status: Implemented.

This specification defines how `system-control-center` starts validated launcher
apps through a fixed systemd template unit. It is the implementation baseline
for the initial app-starting feature.

## Objective

- Start an app when its launcher tile is selected.
- Start configured apps once, in display order, when the control center starts.
- Derive a fixed systemd unit only from a validated app ID.
- Keep D-Bus and job waiting work off the UI thread.
- Show a classified starting, accepted, or failed state without exposing raw
  system or configuration diagnostics.
- Add apps without adding app-specific units or running `daemon-reload`.

Stopping, restarting, log viewing, continuous lifecycle monitoring, package
management, image integrity checking, and polkit policy are out of scope.

## App Layout

The legacy `<apps-dir>/*.json` layout is removed without a compatibility period.
Each direct child directory represents one app:

```text
<apps-dir>/
└── network/
    ├── launcher.json
    ├── rootfs.squashfs
    ├── data/
    └── environment
```

Only `<apps-dir>/<app>/launcher.json` is used for discovery. The `<app>`
directory name must exactly match the validated `id` in `launcher.json`. The ID
is never inferred from the directory name. A mismatch makes the definition
invalid and excludes it from display and starting.

`rootfs.squashfs`, `data/`, and `environment` are runtime inputs to the sample
systemd unit. Their absence does not prevent launcher discovery. Runtime setup
errors are reported through the classified start failure.

## Launcher Schema

```json
{
  "id": "network",
  "label": "Network",
  "short_label": "NET",
  "color": [0, 150, 136],
  "auto_start": false
}
```

| Field | Type | Required | Default |
| --- | --- | --- | --- |
| `id` | string | Yes | None |
| `label` | string | Yes | None |
| `short_label` | string | No | Derived from `label` |
| `color` | three-byte RGB array | No | `39, 124, 236` |
| `auto_start` | boolean | No | `false` |

Unknown fields are rejected. In particular, definitions cannot provide a
command, unit name, D-Bus destination, method, property, or start mode.

An ID is valid when all of the following are true:

- It contains 1 through 64 ASCII bytes.
- Its first byte is a lowercase ASCII letter or digit.
- Every remaining byte is a lowercase ASCII letter, digit, `-`, or `_`.

This rejects uppercase letters, whitespace, `/`, `.`, `@`, `%`, systemd
specifiers, and non-ASCII text. Validation produces a dedicated app ID type;
unit names cannot be constructed from an unvalidated string.

Files are parsed independently. An invalid definition is skipped without
preventing other valid apps from loading. Apps retain the existing deterministic
display ordering by case-insensitive label and then source directory name.

## Unit Contract

A validated ID produces exactly `scc-app@<id>.service`.

The production client subscribes to manager signals and calls
`org.freedesktop.systemd1.Manager.StartUnit(unit, "replace")` on the system bus.
It does not execute a shell, `systemctl`, or another child process. The client
subscribes to `JobRemoved`, matches the object path returned by `StartUnit`, and
waits up to 30 seconds for that job. The timeout does not cancel the systemd
job.

A successful `StartUnit` call only means the request was accepted for
processing. The launcher enters `Accepted` after the matching `JobRemoved`
signal reports the successful `done` result.

Production D-Bus support is enabled through the `systemd-dbus` Cargo feature.
The Linux release tasks enable it explicitly. Normal development builds use a
client that prints the generated unit name to standard output and reports
success without connecting to the system bus. Unit tests use a fake client and
must not connect to a real bus or systemd instance.

## States And Scheduling

Each app has one of these states:

- `Idle`: no request has been made.
- `Starting`: a request is queued or being processed.
- `Accepted`: systemd completed the start job successfully.
- `Failed`: starting failed with a classified reason.

Selecting an app in `Idle`, `Accepted`, or `Failed` changes it to `Starting` and
queues one request. Selecting it again while `Starting` does nothing. Completion
results are collected on the UI thread without blocking and transition the app
to `Accepted` or `Failed`.

On the first UI update after discovery, every `auto_start = true` app is queued
once in display order. Constructing the app alone does not create a worker or
send a start request.
Manual and automatic starts use the same validation, unit construction, client,
queue, and state transitions. One worker processes the FIFO queue sequentially.
A failed automatic start does not stop later requests, and the control center
does not retry automatically.

## Failure Classification

The UI exposes only stable, classified messages:

| Class | Meaning |
| --- | --- |
| Bus unavailable | The system bus connection could not be established. |
| Request rejected | systemd or bus policy rejected the request. |
| Unit unavailable | The generated unit could not be loaded or started. |
| Job failed | The request was accepted but its systemd job failed. |
| Timed out | The matching job did not finish within 30 seconds. |
| Worker unavailable | The background start worker is unavailable. |

Raw D-Bus diagnostics, JSON contents, credentials, host paths, and environment
contents must not be stored in UI state or shown to users.

## Systemd Integration Example

This repository documents the target OS integration but does not install a unit
or tmpfiles.d file. An integrator may adapt this example:

```ini
[Unit]
Description=System Control Center app %i
After=systemd-udevd.service

[Service]
Type=simple
User=root
RootImage=/configured/apps-dir/%i/rootfs.squashfs
BindPaths=/dev
BindPaths=/configured/apps-dir/%i/data:/data
Environment=DISPLAY=:0
EnvironmentFile=-/configured/apps-dir/%i/environment
ExecStart=/bin/app $APP_ARGS
```

`/configured/apps-dir` is a placeholder. During target OS integration it must be
replaced with the same absolute directory configured as `apps_dir` in the
control center startup configuration. Changing that directory requires updating
the installed template unit and running `daemon-reload`. Adding or replacing an
app below an unchanged directory does not.

The target OS is responsible for creating the configured directory and app
`data/` directories with suitable ownership and permissions. The initial
integration runs apps as root and exposes `/dev`; narrowing the user, devices,
runtime paths, and other binds requires a separate security review. GPU and
OS-specific dependencies and binds must be added by the target OS integrator.

The current deployment contract also runs the D-Bus-enabled control center as
root. Its target OS startup mechanism must ensure the system bus is available
before the UI can issue requests. This repository does not provide a control
center service unit or polkit policy; non-root authorization is future work.

The optional `environment` file follows systemd `EnvironmentFile` parsing, not
shell parsing. `APP_ARGS` is expanded according to systemd `ExecStart` rules.
Command substitution, redirection, and other shell features are unavailable.
The environment file must not contain passwords, private keys, tokens, or other
secrets.

## Acceptance Criteria

- `network` produces `scc-app@network.service`; invalid length, characters,
  uppercase, whitespace, and systemd specifiers are rejected.
- Missing IDs, unknown fields, and command or unit fields are rejected and never
  produce a start request.
- An omitted `auto_start` is `false`.
- A directory name that differs from its validated ID is rejected.
- Tile activation queues one non-blocking request with fixed mode `replace`.
- Repeated activation while `Starting` produces no additional request.
- Bus connection, request rejection, unit availability, post-acceptance job
  failure, timeout, and worker loss have classified UI results.
- Automatic starts run once per selected app in display order and continue after
  failures.
- Tests use fake clients without a real system bus.
- Documentation includes the template unit contract and Custom Directory
  integration constraint, without adding installable unit or tmpfiles.d files.
- `vorbere run check`, `vorbere run test`, and `vorbere run ci-build` pass.

## Future Work

- Add an explicit `launcher.json` field for a `rootfs.squashfs` content hash,
  including algorithm, representation, validation timing, and failure behavior.
- Decide whether `rootfs.squashfs` may be a symbolic link. That decision requires
  rules for link destinations, ownership, permissions, replacement races, and
  interaction with content-hash verification.
- Replace root execution and broad device exposure with a reviewed application
  user, authorization policy, device policy, and minimal bind set.
