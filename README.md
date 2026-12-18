# Tracr Workspaces

A clone of Omarchy’s Workspaces widget with one pip beside the owning workspace for each displayed Tracr agent. Hover for the status and title. Left-click to focus the session. Scroll anywhere in the group to switch workspaces. Clicking the current workspace still cycles layouts.

## Install and roll back

Run `./install.sh` from the local Git checkout. It uses Omarchy’s Git installer, disables the old standalone widget if present and enables the clone in the stock widget’s slot. Run `./install.sh --rollback` to restore the stock widget and the installed standalone pips. To return to stock alone, use `omarchy plugin disable seb.tracr-workspaces`.

For a fresh install without the old widget, run `omarchy plugin add /absolute/path/to/Based.TracrPips --enable`. Use `omarchy plugin update seb.tracr-workspaces` to review and install committed updates from that origin. The repository root is the package. It includes a stripped x86-64 Linux executable because Omarchy does not build plugins during installation. Only install trusted revisions.

## How it works

One helper serves all monitors. It reads Tracr’s live activity, terminal host protocol 8 and unseen completion database. Only sessions with displayed controllers qualify. The helper checks the Hyprland instance and emits a stable window ID. Mapping.js joins those IDs to the current monitor’s workspace toplevels, so moving a window updates the pips independently of agent activity. Focus revalidates the conversation and controller through Tracr. Unknown and unloaded states are hidden. Special workspaces without a stock workspace button have no pip location.

## Maintenance

- Run `scripts/build` with Rust, binutils, Python, GNU patch, Node and Omarchy installed. It expects the matching Tracr source in `../Based.Tracr` (tested at 50a7e2eb7e0eb9a3c63341bc54b544ac8c7d4379). Rebuild and review the binary when changing Rust or Tracr.
- The only fork is `upstream/Workspaces.qml` from Omarchy 4.6.1-1 plus `patches/workspaces.patch`. Keep the upstream IPC name. Run `scripts/sync.py "$OMARCHY_PATH/shell/plugins/bar/widgets/Workspaces.qml"`, then `scripts/sync.py --check` and `node scripts/test.mjs`. A patch conflict stops generation. Review upstream and refresh the patch manually if needed.
- The weekly and manual GitHub workflow checks out omacom/omarchy, reapplies the patch and runs mapping tests before opening a draft review PR. It requires GitHub Actions permission to create PRs. It never merges. Review both QML files, preview with `omarchy agent look plugin .`, then verify workspace moves, focus, layout switching and scrolling in the shell.
- Upstream licenses are in `upstream/`.
