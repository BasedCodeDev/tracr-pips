# Tracr Workspaces

See which [Tracr](https://github.com/BasedCodeDev/tracr) agents are running, waiting or finished without leaving your current workspace. Each displayed session gets a status pip beside its workspace in Omarchy. The pip follows the window when you move it to another workspace or monitor.

![Omarchy workspace bar showing idle circles beside several workspaces and a green running spinner beside workspace 4](docs/tracr-workspaces.png)

Hover over a pip for the session title and status. Click it to focus the session, even on a different workspace. Scroll to switch workspaces or click the active workspace icon to cycle layouts.

| Pip | Status |
| --- | --- |
| Green spinner ⠋ | Running |
| Pale yellow ○ | Idle |
| Lavender ✓ | Finished with an unseen result |
| Orange ? | Waiting for approval, input or both, or waiting without a specified reason |
| Red ! | Error |

## Install on Omarchy

Use an x86-64 Linux installation of Omarchy with the Quickshell bar and Tracr running. The plugin includes a compiled helper, so you don't need Rust. Omarchy plugins run with your user permissions. Review the repository before enabling it.

```sh
omarchy plugin add https://github.com/BasedCodeDev/tracr-pips.git --enable
```

The plugin replaces the built-in Workspaces widget. If you already use the older standalone pips, disable them with `omarchy plugin disable seb.tracr-pips` to avoid duplicates.

To review and install updates, run `omarchy plugin update seb.tracr-workspaces`. To restore the stock workspace widget, run `omarchy plugin disable seb.tracr-workspaces`.

## Local development install

Run `./install.sh` from a local Git checkout to use that checkout as the update source. This disables the old standalone widget if present. Run `./install.sh --rollback` to restore the stock widget and the installed standalone pips.

## How it works

One helper serves all monitors. It reads Tracr’s live activity, terminal host protocol 8 and unseen completion database. Only sessions with displayed controllers qualify. The helper checks the Hyprland instance and emits a stable window ID. Mapping.js joins those IDs to the current monitor’s workspace toplevels, so moving a window updates the pips independently of agent activity. Focus revalidates the conversation and controller through Tracr. Unknown and unloaded states are hidden. Special workspaces without a stock workspace button have no pip location.

## Maintenance

- Run `scripts/build` with Rust, binutils, Python, GNU patch, Node and Omarchy installed. It expects the matching Tracr source in `../Based.Tracr` (tested at 50a7e2eb7e0eb9a3c63341bc54b544ac8c7d4379). Rebuild and review the binary when changing Rust or Tracr.
- The only fork is `upstream/Workspaces.qml` from Omarchy 4.6.1-1 plus `patches/workspaces.patch`. Keep the upstream IPC name. Run `scripts/sync.py "$OMARCHY_PATH/shell/plugins/bar/widgets/Workspaces.qml"`, then `scripts/sync.py --check` and `node scripts/test.mjs`. A patch conflict stops generation. Review upstream and refresh the patch manually if needed.
- The weekly and manual GitHub workflow checks out omacom/omarchy, reapplies the patch and runs mapping tests before opening a draft review PR. It requires GitHub Actions permission to create PRs. It never merges. Review both QML files, preview with `omarchy agent look plugin .`, then verify workspace moves, focus, layout switching and scrolling in the shell.
- Upstream licenses are in `upstream/`.
