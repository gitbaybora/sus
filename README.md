# sus

A distraction-free writing app with analog themes, now as a Windows app with tabs for files and terminals.

## Getting the app

Download the installer from the latest [release](https://github.com/gitbaybora/sus/releases/latest) (`sus_x.y.z_x64-setup.exe`) and run it. Windows may warn that the app is unrecognised (it isn't code-signed with a Microsoft certificate): choose **More info → Run anyway**.

After that, sus updates itself. It checks for a new release when it starts and every few hours, and asks before installing. You can also check from the menu (**Check for updates**, or Ctrl Shift U).

## Releasing an update

1. Bump the version in `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `package.json`, and write what changed in `RELEASE_NOTES.md`.
2. Push to `main`. The **Build Windows app** action sees a version with no release yet, signs the build and publishes the release with `latest.json`, which installed apps read. (Pushes that don't change the version just make a test build.)

Signing needs two repository secrets: `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Keep a copy of both somewhere safe: without them, installed copies can't be updated.

Every push to `main` also builds a test installer, attached to the Actions run.

## What's inside

- `dist/` — the app itself (HTML, CSS, JS), with the fonts and the terminal library bundled so it works offline.
- `src-tauri/` — the small native shell: real files, native open/save dialogs, and terminals (cmd, PowerShell, PowerShell 7 and WSL, through Windows' own console system).

## Keys

Every command has a shortcut. Press **F1** in the app for the full, searchable list. The main ones:

| Keys | What |
|---|---|
| Ctrl N / Ctrl O / Ctrl S | New, open, save (Ctrl Shift S: save as) |
| Ctrl W | Close tab (Ctrl Shift W in a terminal) |
| Ctrl Tab, Ctrl 1–9 | Switch tabs |
| Ctrl ` | New terminal |
| Ctrl F / Ctrl H | Find / find and replace (Ctrl Shift F in a terminal) |
| Ctrl = / Ctrl − / Ctrl 0 | Bigger, smaller, default text size |
| Ctrl Alt ← → | Previous / next theme |
| Ctrl Alt T | Text only: just the theme's lettering and background |
| Ctrl E | Export |
| F1 | All shortcuts |

Unsaved changes are kept when you close the app and come back with your tabs next time.

## Building it yourself

Needs Node 20+ and Rust. Then `npm ci` and `npx tauri build`.
