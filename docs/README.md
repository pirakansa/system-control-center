# Documentation

This directory keeps detailed documentation for `system-control-center`.
The top-level `README.md` stays onboarding-first; workflow details and
implemented behavior contracts live here.

The documentation is split by responsibility:

- User guides explain how to operate the app in local workflows.
- Specification references define implemented behavior, schemas, defaults, and
  validation boundaries.

## User Guides

Start here when you want to run or configure the app.

- [Getting started](user-guides/getting-started.md): set up, build, launch, and
  validate the desktop app.
- [Interface](user-guides/interface.md): use the visible launcher UI and read
  app status.
- [Launcher apps](user-guides/launcher-apps.md): create local JSON app files and
  point startup at a custom app directory.

## Specification References

Use these when you need exact implemented contracts.

- [Application behavior](specifications/application-behavior.md): runtime state,
  UI layout, responsive sizing, fonts, native options, and renderer settings.
- [Development tasks](specifications/development-tasks.md): `vorbere` task
  contracts for build, test, check, assets, and release commands.
- [Launcher app discovery](specifications/launcher-app-discovery.md): JSON app
  schema, directory loading, ordering, defaults, and error behavior.
- [Launcher app starting](specifications/app-launching.md): validated app start
  requests, UI states, systemd behavior, and integration guidance.
- [Startup configuration](specifications/startup-configuration.md): startup
  argument parsing and launcher app directory selection.
- [Validation coverage](specifications/validation-coverage.md): behavior covered
  by the current test suite.
