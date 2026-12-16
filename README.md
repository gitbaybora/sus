# sus

A distraction-free writing app with analog themes, now as a Windows app with tabs for files and terminals.

## Getting the app

Every push to `main` builds a Windows installer automatically:

1. Open the **Actions** tab on GitHub and click the latest **Build Windows app** run.
2. Download **sus-windows-installer** at the bottom of the page and unzip it.
3. Run the `.exe` installer. Windows may warn that the app is unrecognised (it isn't code-signed yet): choose **More info → Run anyway**.

## What's inside

- `dist/` — the app itself (HTML, CSS, JS), with the fonts and the terminal library bundled so it works offline.
- `src-tauri/` — the small native shell: real files, native open/save dialogs, and terminals (cmd, PowerShell, PowerShell 7 and WSL, through Windows' own console system).

## Keys

| Keys | What |
|---|---|
| Ctrl N / Ctrl O / Ctrl S | New, open, save (Ctrl Shift S: save as) |
| Ctrl W | Close tab (Ctrl Shift W in a terminal) |
| Ctrl Tab, Ctrl 1–9 | Switch tabs |
| Ctrl ` | New terminal |
| Ctrl F / Ctrl H | Find / find and replace (Ctrl Shift F in a terminal) |
| Ctrl C / Ctrl V in a terminal | Copy when text is selected, otherwise interrupt / paste |
| Ctrl Alt ← → | Previous / next theme |

Unsaved changes are kept when you close the app and come back with your tabs next time.

## Building it yourself

Needs Node 20+ and Rust. Then `npm ci` and `npx tauri build`.
