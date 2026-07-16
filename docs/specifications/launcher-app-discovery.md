# Launcher App Discovery

Status: Implemented.

This reference defines how launcher apps are loaded from one configured app
directory. Starting discovered apps is specified separately in
[Launcher app starting](app-launching.md).

## Directory Layout

The loader reads direct child directories only:

```text
<apps-dir>/
└── network/
    └── launcher.json
```

The legacy `<apps-dir>/*.json` layout is not supported. Non-directory children,
directories without `launcher.json`, and files below deeper nested directories
are ignored.

Directory handling rules:

- A missing app directory produces an empty list.
- A path that exists but is not a directory is an error.
- A directory read failure is an error.
- Each `launcher.json` is parsed independently; invalid definitions are skipped.
- The directory name must exactly match the validated JSON `id`.
- The ID is read from JSON and is never inferred from a path.

## JSON Schema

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
| `color` | array of three bytes | No | `39, 124, 236` |
| `auto_start` | boolean | No | `false` |

Unknown fields are rejected. Definitions containing `command`, a systemd unit,
or other undeclared launch controls are therefore invalid.

`id` contains 1 through 64 ASCII bytes. The first byte is a lowercase ASCII
letter or digit. Later bytes additionally allow `-` and `_`. Uppercase,
whitespace, punctuation such as `/`, `.`, `@`, and `%`, non-ASCII text, and
systemd specifiers are rejected.

`label` and an explicitly provided `short_label` must be non-empty after
trimming. A missing short label is derived by taking up to three initials from a
multiword label or the first three characters from a single-word label, then
uppercasing ASCII letters.

## Ordering

Valid apps are sorted by case-insensitive `label`, then by source directory
name. This display order is also the automatic-start queue order.

## Error Boundary

Top-level source errors prevent launcher construction. Per-app JSON, schema,
ID, label, and directory-name errors exclude only that app. Diagnostics must not
include JSON contents, credentials, environment values, or authentication data.

## Acceptance Criteria

- A valid `<apps-dir>/network/launcher.json` appears as one launcher item.
- A direct `<apps-dir>/network.json` file is ignored.
- Missing and empty app directories produce an empty item list.
- Valid apps remain available when another app definition is invalid.
- Missing IDs, invalid IDs, unknown fields, and mismatched directory names are
  rejected.
- Omitted optional display fields and `auto_start` use documented defaults.
- Multiple valid apps use deterministic display ordering.
