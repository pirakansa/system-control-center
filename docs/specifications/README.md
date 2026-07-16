# Specification References

These references describe implemented behavior that should remain stable as the
app evolves. Code and passing tests are the source of truth.

## Product Scope

`system-control-center` is a Rust desktop app built with `egui`/`eframe`. The
current implemented scope is:

- Native desktop startup through `eframe::run_native`.
- Native rendering through the default `eframe` renderer.
- A launcher-style grid populated from local JSON app definitions.
- Responsive UI scaling based on the physical viewport short side.
- Embedded Noto Sans CJK JP font registration for proportional and monospace
  text.
- Local development, validation, and release tasks through `vorbere`.

Out of current scope:

- Category-specific control screens.
- Reading or writing operating system settings.
- Persistent user preferences.
- Network services or external backends.
- Cross-device state synchronization.

## References

- [Application behavior](application-behavior.md): runtime state, launcher
  activation, responsive sizing, native options, font registration, and
  renderer configuration.
- [Development tasks](development-tasks.md): task contracts for assets, build,
  run, checks, tests, and release archives.
- [Launcher app discovery](launcher-app-discovery.md): loading launcher apps
  from JSON files in one configured directory.
- [Launcher app starting](app-launching.md): validated IDs, start scheduling,
  systemd D-Bus behavior, UI states, and target OS integration guidance.
- [Startup configuration](startup-configuration.md): selecting the launcher app
  directory through a startup configuration file.
- [Validation coverage](validation-coverage.md): behavior covered by current
  unit and smoke tests.
