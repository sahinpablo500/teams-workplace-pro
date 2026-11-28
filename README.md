<h1 align="center">Teams Workplace Pro - Team Project & Task Coordination Hub for Windows 10/11</h1>

<p align="center"><i>Teams Workplace Pro is a Windows desktop client for organizing team projects, assigning tasks, and tracking deadlines in shared workspaces. It is built for managers and staff who coordinate daily work from a single dashboard. This page documents requirements, configuration paths, shortcuts, CLI flags, and common fixes.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-44cc11?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Teams Workplace Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sahinpablo500.github.io/teams-workplace-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#workspace-comparison">Workspace Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Teams Workplace Pro runs as a native Windows application that connects to a shared workspace backend and keeps projects, task boards, files, and deadline feeds synchronized locally.

### What It Does

The client maintains a local cache of every workspace you belong to, renders Kanban and list views of assigned tasks, aggregates due dates into a unified timeline, and syncs file attachments through the configured backend.

### Who It Is For

Project managers, team leads, and staff who need offline-tolerant access to task assignment, deadline tracking, and file updates without opening a browser tab per workspace.

### What Ships in the Build

The installer bundles the main `twp.exe` shell, the `twp-cli.exe` helper, a tray agent, and the workspace sync service. Updates are delivered on the stable or beta channel through the built-in updater.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 version 1809 (build 17763) | Windows 11 22H2 or later |
| CPU | Dual-core 1.8 GHz x64 | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling |
| Storage | 500 MB free (plus workspace cache) | 2 GB free on SSD |
| Workspace sync | Online-only mode | Local cache with 1 GB allocation |

## Key Features

* **Unified Task Inbox** , aggregates assigned tasks from every joined workspace into one filterable queue.
* **Kanban and List Views** , switch board rendering per project without leaving the dashboard window.
* **Deadline Timeline** , plots due dates across projects and highlights items slipping within the next 72 hours.
* **Shared File Attachments** , syncs workspace files to the local cache and flags conflicts on re-upload.
* **Offline Write Queue** , buffers task edits and comments while disconnected and replays them on reconnect.
* **Role-Aware Permissions** , applies manager and staff permission sets to every project surface at login.
* **Tray Quick Actions** , exposes add-task, status toggle, and focus mode from the system tray menu.
* **Audit Log Export** , writes workspace activity history to CSV for a selected date range.

## Configuration

| Path | Purpose |
| --- | --- |
| `%APPDATA%\TeamsWorkplacePro\config.json` | Primary user settings: sync, keybinds, telemetry |
| `%APPDATA%\TeamsWorkplacePro\workspaces\` | Per-workspace metadata and view state |
| `%LOCALAPPDATA%\TeamsWorkplacePro\cache\` | Offline task cache and file attachment staging |
| `%LOCALAPPDATA%\TeamsWorkplacePro\logs\` | Rotating diagnostic logs, one file per session |
| `%PROGRAMDATA%\TeamsWorkplacePro\policy.json` | Machine-wide policy overrides pushed by administrators |
| `%APPDATA%\TeamsWorkplacePro\updater\channel` | Plain-text update channel selector |

| Setting | Default | Notes |
| --- | --- | --- |
| `sync.intervalSeconds` | `120` | Polling cadence for workspace refresh |
| `sync.offlineQueue` | `true` | Buffer writes while disconnected |
| `ui.startMinimized` | `false` | Launch to tray instead of dashboard |
| `updates.channel` | `stable` | Accepts `stable` or `beta` |
| `logging.level` | `info` | Accepts `error`, `warn`, `info`, `debug` |
| `telemetry.enabled` | `true` | Anonymous usage counters only |
| `shortcuts.enabled` | `true` | Global hotkeys for quick task capture |
| `cache.maxSizeMB` | `1024` | Local attachment cache ceiling |

## Workspace Comparison

| Mode | Local Cache | Sync Latency (typical) | Offline Writes | When to Pick |
| --- | --- | --- | --- | --- |
| Online | Disabled | 2 to 5 s | Not supported | Always-connected desktops |
| Balanced | 512 MB | 5 to 15 s | Queued | Mixed office and remote use |
| Offline First | 1024 MB | 15 to 60 s | Full queue | Field staff and unstable networks |
| Read Only | 256 MB | 10 to 30 s | Not supported | Contractors and auditors |
| Kiosk | Disabled | 5 to 10 s | Not supported | Shared station dashboards |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Open quick task capture | `Ctrl+Alt+N` |
| Jump to task inbox | `Ctrl+Shift+I` |
| Toggle Kanban and list view | `Ctrl+Shift+L` |
| Open workspace switcher | `Ctrl+Shift+W` |
| Toggle focus mode (hide sidebar) | `Ctrl+Shift+F` |
| Mark selected task complete | `Ctrl+Enter` |
| Open deadline timeline | `Ctrl+T` |
| Copy task link to clipboard | `Ctrl+Shift+C` |
| Force sync now | `F5` |
| Open settings | `Ctrl+,` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--workspace` | `<id>` | Open the client directly on a workspace by ID |
| `--sync-now` | none | Trigger an immediate sync and exit |
| `--export-audit` | `<path>` | Write activity audit log CSV to the given path |
| `--mode` | `<online\|balanced\|offline\|readonly>` | Override the sync mode for this session |
| `--headless` | none | Run the sync service without opening the dashboard |
| `--log-level` | `<error\|warn\|info\|debug>` | Set log verbosity for the session |
| `--reset-cache` | none | Clear the local attachment and task cache |
| `--version` | none | Print the client version and exit |

```
twp-cli.exe --workspace ws-4f9c --mode balanced --sync-now --log-level debug
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Success |
| `2` | Invalid argument or unknown flag |
| `3` | Workspace not found or access denied |
| `4` | Sync failed after retries |
| `5` | Cache path not writable |

## Troubleshooting

### Dashboard shows stale tasks after reconnecting

The client reconnects but the task list does not refresh until the next polling interval.

1. Press `F5` to force a sync and confirm the queue drains.
2. Open settings and verify `sync.intervalSeconds` has not been raised.
3. Check `%LOCALAPPDATA%\TeamsWorkplacePro\logs\` for `sync.queue.blocked` entries.
4. If entries persist, run `twp-cli.exe --reset-cache` while the client is closed.

### Global shortcuts stop working after a docked session

Quick capture and focus hotkeys fail to fire after an RDP or dock re-init.

1. Open the tray menu and toggle `shortcuts.enabled` off and on.
2. Confirm no other app holds `Ctrl+Alt+N` via a shortcut conflict checker.
3. Restart the tray agent from Task Manager (`twp-agent.exe`).
4. Sign out and back in if the hotkey handler still does not register.

### Attachment uploads fail with permission errors

Files upload from one workspace but fail with access denied in another.

1. Confirm your role in that workspace is staff or above.
2. Check `cache.maxSizeMB`; a full cache rejects oversized files.
3. Clear `%LOCALAPPDATA%\TeamsWorkplacePro\cache\staging\` manually.
4. Re-open the file from the workspace view rather than dragging it in.

### Policy settings override local changes

Edits to `config.json` are silently reverted on next launch.

1. Inspect `%PROGRAMDATA%\TeamsWorkplacePro\policy.json` for locked keys.
2. Ask your administrator to relax the relevant policy key.
3. Do not hand-edit `config.json` while the client is running.
4. Restart the client after policy changes propagate.

## FAQ

### Can two workspaces use different sync modes at once?

No. The sync mode is applied client-wide in the current build, so switching to Offline First affects all joined workspaces. Per-workspace overrides are tracked on the public roadmap.

### Does the headless service run without a signed-in desktop session?

It requires an active user session to read the token vault. Running `--headless` as a Windows service needs the credential delegation flag set by your administrator.

### How are offline task edits reconciled if the same task changes on the server?

The offline queue replays edits in order and flags a conflict dialog when the server revision is newer. Conflicts are logged to the audit CSV with both revision IDs.

## Notes

Teams Workplace Pro is an independent product name. Windows 10 and Windows 11 are trademarks of Microsoft Corporation. Any third-party service names referenced belong to their respective owners.