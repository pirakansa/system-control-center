# Documentation

This directory keeps detailed documentation for `system-control-center`.
Top-level `README.md` stays focused on onboarding; longer workflow and
behavior details live here.

The structure follows the same broad split used by the referenced ghTimeLine
documentation: practical user guides are separate from specification-style
references.

## User Guides

- [Getting started](user-guides/getting-started.md): set up, build, and run the
  desktop app.
- [Interface](user-guides/interface.md): use the launcher grid and understand
  the visible app state.

## Specification References

- [Application behavior](specifications/application-behavior.md): implemented
  UI behavior, responsive sizing, fonts, native options, and renderer settings.
- [Development tasks](specifications/development-tasks.md): `vorbere` task
  contracts for build, test, check, assets, and release commands.
- [Launcher app discovery](specifications/launcher-app-discovery.md): JSON app
  file schema and directory loading behavior.
- [Startup configuration](specifications/startup-configuration.md): startup
  config file option and launcher app directory selection.
- [Validation coverage](specifications/validation-coverage.md): behavior covered
  by the current test suite.
