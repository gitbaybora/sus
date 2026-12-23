# sus

A distraction-free writing app with analog themes, for Windows, Mac and Linux (including Steam Deck), with tabs for files and terminals.

![Writing in the Paper theme](docs/screenshots/01-paper.png)

<table>
<tr>
<td width="50%"><img src="docs/screenshots/03-teletext.png" alt="Teletext theme"><br><sub><b>Teletext.</b> A ticking page header, a double-height title and coloured Fastext buttons.</sub></td>
<td width="50%"><img src="docs/screenshots/02-terminal.png" alt="A PowerShell tab in the Green terminal theme"><br><sub><b>Terminals as tabs.</b> PowerShell, cmd or WSL (zsh on a Mac), styled by the theme.</sub></td>
</tr>
<tr>
<td><img src="docs/screenshots/04-digital-watch.png" alt="Digital watch theme"><br><sub><b>Digital watch.</b> Segment lettering, a live clock and a backlight (Ctrl L).</sub></td>
<td><img src="docs/screenshots/05-pocket-console.png" alt="Pocket console theme"><br><sub><b>Pocket console.</b> Four shades of green on a dotty LCD.</sub></td>
</tr>
<tr>
<td><img src="docs/screenshots/06-themes.png" alt="Theme panel showing the Old screens group"><br><sub><b>Themes in groups,</b> each with a text-only mode (Ctrl Alt T).</sub></td>
<td><img src="docs/screenshots/07-shortcuts.png" alt="Keyboard shortcuts list"><br><sub><b>A shortcut for everything.</b> F1 lists them all.</sub></td>
</tr>
</table>

## Formatting

Files stay plain `.txt` or `.md`, but sus styles Markdown as you write: headings get bigger, **bold** looks bold, *italic* looks italic, and lists, quotes and `code` look the part. The markers stay in the file, so it opens anywhere; on screen you can show them, fade them, or hide them completely (Ctrl Shift M). Each theme has its own take: CRT bold glows brighter, Teletext turns it yellow, pixel and segment fonts shout headings in capitals. Word export turns it all into real formatting.

| Keys | What |
|---|---|
| Ctrl B / Ctrl I | Bold / italic |
| Ctrl Shift X | Strikethrough |
| Ctrl K | Link |
| Ctrl Alt 1 / 2 / 3, Ctrl Alt 0 | Heading levels, back to a paragraph |
| Ctrl Shift 8 / 7 / 9 | Bullet list / numbered list / quote |
| Ctrl Shift M | Markers: fade, hide or show |
| Ctrl Alt F | Styled Markdown on or off |

## Getting the app

Download from the latest [release](https://github.com/gitbaybora/sus/releases/latest).

**Windows:** run `sus_x.y.z_x64-setup.exe`. Windows may warn that the app is unrecognised (it isn't code-signed with a Microsoft certificate): choose **More info → Run anyway**.

**Mac (Apple silicon and Intel):** open `sus_x.y.z_universal.dmg` and drag sus into Applications. The app isn't notarised by Apple, so the first time you open it macOS will refuse. Go to **System Settings → Privacy & Security**, scroll down and click **Open Anyway** next to sus. (Or in Terminal: `xattr -cr /Applications/sus.app`.) You only need to do this once.

**Linux:** download `sus_x.y.z_amd64.AppImage`, make it executable (`chmod +x sus_*.AppImage`, or right-click → Properties → Permissions → "Allow executing file as program") and run it. Debian and Ubuntu users can install the `.deb` instead.

**Steam Deck:** switch to Desktop Mode, download the AppImage with the browser and move it somewhere permanent, such as `~/Applications`. Right-click it → Properties → Permissions → tick **Is executable**, then double-click to run. To launch it from Gaming Mode, right-click the AppImage → **Add to Steam**. Writing is far nicer in Desktop Mode with a keyboard attached; in Gaming Mode, Steam + X brings up the on-screen keyboard.

After that, sus updates itself. It checks for a new release when it starts and every few hours, and asks before installing. You can also check from the menu (**Check for updates**, Ctrl Shift U, or ⌘⇧U on a Mac).

On a Mac, shortcuts use ⌘ where Windows uses Ctrl (and ⌃⌥ for the Ctrl Alt ones), terminals open your login shell (zsh by default), and ⌘N / ⌘O / ⌘W work in terminal tabs too.

## Releasing an update

1. Bump the version in `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `package.json`, and write what changed in `RELEASE_NOTES.md`.
2. Push to `main`. The **Build sus** action builds Windows and Mac, sees a version with no release yet, signs the build and publishes the release with `latest.json`, which installed apps read. (Pushes that don't change the version just make a test build.)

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
