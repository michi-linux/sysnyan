# Roadmap

Sysnyan is a fork of [mah3uz/sysman](https://github.com/mah3uz/sysman) for Michi Linux. The collector and the app
come from upstream (see `DESIGN.md` and `docs/APP-DESIGN.md`); this file tracks what the fork adds and what is still
open. Nothing here has a date.

## Done

- Renamed to Sysnyan (`sysnyan`, `sysnyand`, `sysnyan-helper`), with a one-time migration of `~/.config/sysman` and
  `~/.local/share/sysman`, history included.
- Michi Carbonfox as the only built-in theme, with a separate interface accent colour.
- Theme selector in Settings, reading theme files from `~/.config/sysnyan/themes/`.
- Own icon, banner and a symbolic icon for notifications and trays.
- Upstream's website, AUR packages and their release recipes removed; install paths, documentation and CI point at this
  repository.

## Next

1. **Custom themes**, tracked in [#1](https://github.com/michi-linux/sysnyan/issues/1): a combobox instead of one
   button per theme, the format documented, an example theme shipped, live reload, and theme errors shown in Settings.
2. **Alerts in `sysnyand`.** The one item left from upstream's plan (`DESIGN.md`, "Status and next steps"). Evaluated
   in the daemon so they fire with the app closed, delivered as freedesktop notifications using the symbolic icon.
3. **A first release.** `just release X.Y.Z` tags and pushes; the release workflow builds the generic tarball, the
   `.deb` and `install.sh` and publishes them. It has never run for this repository, so the first tag is also its
   test. Until then `dist/install.sh` and the README's Debian instructions have nothing to download.
4. **Package for Michi Linux.** Build and install Sysnyan with the distribution's own tooling, with the collector
   enabled for the user session.

## Later

Open items from upstream's "Not in scope yet" (`DESIGN.md`), in no particular order:

- Docker container names in the collector.
- ARM CPUs.
- systemd service and mdraid collectors.

Also open:

- Intel GPU support is tested against fixtures only, not on hardware.
- Document enabling `sysnyan-helper` (energy, SMART, per-process network), which is off by default.

## Not planned

- **A visual theme editor.** A theme is a short text file; edit it and let live reload show the result.
- **Built-in light and dark themes.** A theme file can set `mode = "light"` and any colours it likes.
