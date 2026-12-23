// sus desktop: a thin native shell around the sus web app.
// It gives the page real files, native dialogs and real terminals (ConPTY on Windows).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use serde::Serialize;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_updater::UpdaterExt;

/* ---------- terminals ---------- */

struct Session {
    writer: Box<dyn Write + Send>,
    master: Box<dyn MasterPty + Send>,
    child: Box<dyn Child + Send + Sync>,
}

#[derive(Default)]
struct Terminals {
    next: AtomicU32,
    sessions: Mutex<HashMap<u32, Session>>,
}

#[derive(Clone, Serialize)]
struct PtyData {
    id: u32,
    data: String, // base64 bytes, so split UTF-8 sequences survive the trip
}

#[derive(Clone, Serialize)]
struct PtyExit {
    id: u32,
}

#[derive(Serialize)]
struct ShellInfo {
    id: String,
    name: String,
    program: String,
}

fn exists_on_path(exe: &str) -> bool {
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            if dir.join(exe).is_file() {
                return true;
            }
        }
    }
    false
}

#[tauri::command]
fn list_shells() -> Vec<ShellInfo> {
    let mut out = Vec::new();
    if cfg!(windows) {
        if exists_on_path("pwsh.exe") {
            out.push(ShellInfo { id: "pwsh".into(), name: "PowerShell 7".into(), program: "pwsh.exe".into() });
        }
        out.push(ShellInfo { id: "powershell".into(), name: "Windows PowerShell".into(), program: "powershell.exe".into() });
        out.push(ShellInfo { id: "cmd".into(), name: "Command Prompt".into(), program: "cmd.exe".into() });
        if exists_on_path("wsl.exe") {
            out.push(ShellInfo { id: "wsl".into(), name: "WSL".into(), program: "wsl.exe".into() });
        }
    } else {
        let fallback = if cfg!(target_os = "macos") { "/bin/zsh" } else { "/bin/bash" };
        let sh = std::env::var("SHELL").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| fallback.into());
        out.push(ShellInfo { id: "default".into(), name: sh.rsplit('/').next().unwrap_or("shell").to_string(), program: sh });
    }
    out
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

#[tauri::command]
fn pty_spawn(
    app: AppHandle,
    terms: State<'_, Arc<Terminals>>,
    program: String,
    cwd: Option<String>,
    cols: u16,
    rows: u16,
) -> Result<u32, String> {
    let pty = native_pty_system();
    let pair = pty
        .openpty(PtySize { rows: rows.max(2), cols: cols.max(2), pixel_width: 0, pixel_height: 0 })
        .map_err(|e| e.to_string())?;
    let mut cmd = CommandBuilder::new(&program);
    if cfg!(unix) {
        // a login shell, so PATH (Homebrew etc.) matches the user's Terminal app
        cmd.arg("-l");
        if std::env::var_os("LANG").is_none() {
            cmd.env("LANG", "en_US.UTF-8");
        }
    }
    let dir = cwd.map(PathBuf::from).filter(|p| p.is_dir()).or_else(home_dir);
    if let Some(d) = dir {
        cmd.cwd(d);
    }
    cmd.env("TERM", "xterm-256color");
    cmd.env("COLORTERM", "truecolor");
    let child = pair.slave.spawn_command(cmd).map_err(|e| e.to_string())?;
    drop(pair.slave);
    let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
    let writer = pair.master.take_writer().map_err(|e| e.to_string())?;

    let id = terms.next.fetch_add(1, Ordering::SeqCst) + 1;
    terms
        .sessions
        .lock()
        .map_err(|e| e.to_string())?
        .insert(id, Session { writer, master: pair.master, child });

    let app2 = app.clone();
    std::thread::spawn(move || {
        let mut buf = [0u8; 16384];
        loop {
            match reader.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let _ = app2.emit("pty-data", PtyData { id, data: B64.encode(&buf[..n]) });
                }
            }
        }
        let _ = app2.emit("pty-exit", PtyExit { id });
    });
    Ok(id)
}

#[tauri::command]
fn pty_write(terms: State<'_, Arc<Terminals>>, id: u32, data: String) -> Result<(), String> {
    let mut map = terms.sessions.lock().map_err(|e| e.to_string())?;
    if let Some(s) = map.get_mut(&id) {
        s.writer.write_all(data.as_bytes()).map_err(|e| e.to_string())?;
        s.writer.flush().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn pty_resize(terms: State<'_, Arc<Terminals>>, id: u32, cols: u16, rows: u16) -> Result<(), String> {
    let map = terms.sessions.lock().map_err(|e| e.to_string())?;
    if let Some(s) = map.get(&id) {
        s.master
            .resize(PtySize { rows: rows.max(2), cols: cols.max(2), pixel_width: 0, pixel_height: 0 })
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn pty_kill(terms: State<'_, Arc<Terminals>>, id: u32) -> Result<(), String> {
    let mut map = terms.sessions.lock().map_err(|e| e.to_string())?;
    if let Some(mut s) = map.remove(&id) {
        let _ = s.child.kill();
    }
    Ok(())
}

/* ---------- files ---------- */

#[derive(Serialize)]
struct FileText {
    path: String,
    text: String,
    crlf: bool,
    bom: bool,
}

#[tauri::command]
fn read_text(path: String) -> Result<FileText, String> {
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    let bom = bytes.starts_with(&[0xEF, 0xBB, 0xBF]);
    let body = if bom { &bytes[3..] } else { &bytes[..] };
    let text = String::from_utf8_lossy(body).to_string();
    let crlf = text.contains("\r\n");
    Ok(FileText { path, text: text.replace("\r\n", "\n"), crlf, bom })
}

#[tauri::command]
fn write_text(path: String, text: String, crlf: bool, bom: bool) -> Result<(), String> {
    let body = if crlf { text.replace("\r\n", "\n").replace('\n', "\r\n") } else { text };
    let mut bytes = Vec::with_capacity(body.len() + 3);
    if bom {
        bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    }
    bytes.extend_from_slice(body.as_bytes());
    // write to a temporary file first, then swap it in, so a crash never leaves half a file
    let tmp = format!("{}.sus-tmp", path);
    std::fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).or_else(|_| {
        let _ = std::fs::remove_file(&tmp);
        std::fs::write(&path, &bytes)
    })
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn write_bytes(path: String, data: String) -> Result<(), String> {
    let bytes = B64.decode(data).map_err(|e| e.to_string())?;
    std::fs::write(&path, bytes).map_err(|e| e.to_string())
}

#[tauri::command]
fn file_stamp(path: String) -> Option<u64> {
    std::fs::metadata(&path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_millis() as u64)
}

#[tauri::command]
async fn open_dialog(app: AppHandle) -> Vec<String> {
    app.dialog()
        .file()
        .add_filter("Text", &["txt", "md", "markdown", "text", "log", "csv", "json"])
        .add_filter("All files", &["*"])
        .blocking_pick_files()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|p| p.into_path().ok())
        .map(|p| p.to_string_lossy().to_string())
        .collect()
}

#[tauri::command]
async fn save_dialog(app: AppHandle, name: String, ext: String) -> Option<String> {
    let label = match ext.as_str() {
        "docx" => "Word document",
        "md" => "Markdown",
        _ => "Text",
    };
    app.dialog()
        .file()
        .set_file_name(&name)
        .add_filter(label, &[ext.as_str()])
        .blocking_save_file()
        .and_then(|p| p.into_path().ok())
        .map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
async fn pick_folder(app: AppHandle) -> Option<String> {
    app.dialog()
        .file()
        .blocking_pick_folder()
        .and_then(|p| p.into_path().ok())
        .map(|p| p.to_string_lossy().to_string())
}

/// Files passed on the command line ("Open with sus", double-clicked .txt files).
#[tauri::command]
fn launch_files() -> Vec<String> {
    std::env::args()
        .skip(1)
        .filter(|a| !a.starts_with('-') && std::path::Path::new(a).is_file())
        .collect()
}

/* ---------- window ---------- */

#[tauri::command]
fn toggle_fullscreen(window: tauri::WebviewWindow) -> Result<bool, String> {
    let on = !window.is_fullscreen().map_err(|e| e.to_string())?;
    window.set_fullscreen(on).map_err(|e| e.to_string())?;
    Ok(on)
}

#[tauri::command]
fn set_title(window: tauri::WebviewWindow, title: String) -> Result<(), String> {
    window.set_title(&title).map_err(|e| e.to_string())
}

/// The page has said it is fine to close (nothing unsaved, or the person chose).
#[tauri::command]
fn quit_now(app: AppHandle, guard: State<'_, CloseGuard>, terms: State<'_, Arc<Terminals>>) {
    guard.0.store(true, Ordering::SeqCst);
    if let Ok(mut map) = terms.sessions.lock() {
        for (_, mut s) in map.drain() {
            let _ = s.child.kill();
        }
    }
    app.exit(0);
}

struct CloseGuard(AtomicBool);

/* ---------- updates (GitHub Releases, signed) ---------- */
#[tauri::command]
fn app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
async fn check_update(app: AppHandle) -> Result<Option<serde_json::Value>, String> {
    let up = app.updater().map_err(|e| e.to_string())?;
    match up.check().await.map_err(|e| e.to_string())? {
        Some(u) => Ok(Some(serde_json::json!({
            "version": u.version,
            "current": u.current_version,
            "notes": u.body.clone().unwrap_or_default()
        }))),
        None => Ok(None),
    }
}

#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), String> {
    let up = app.updater().map_err(|e| e.to_string())?;
    let Some(u) = up.check().await.map_err(|e| e.to_string())? else {
        return Ok(());
    };
    let h = app.clone();
    let mut got: u64 = 0;
    u.download_and_install(
        move |chunk, total| {
            got += chunk as u64;
            let _ = h.emit("update-progress", serde_json::json!({ "got": got, "total": total }));
        },
        || {},
    )
    .await
    .map_err(|e| e.to_string())?;
    app.restart();
}

/* macOS needs a menu bar: the Edit menu is what makes Cmd+C / Cmd+V / Cmd+Z work in the page,
   and Quit goes through the page so unsaved tabs are kept. There's deliberately no Close Window
   item, so Cmd+W reaches the page and closes a tab. */
#[cfg(target_os = "macos")]
fn mac_menu<R: tauri::Runtime>(app: &AppHandle<R>) -> tauri::Result<tauri::menu::Menu<R>> {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
    let quit = MenuItem::with_id(app, "quit", "Quit sus", true, Some("CmdOrCtrl+Q"))?;
    let app_menu = Submenu::with_items(
        app,
        "sus",
        true,
        &[
            &PredefinedMenuItem::about(app, Some("About sus"), None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        "Window",
        true,
        &[&PredefinedMenuItem::minimize(app, None)?, &PredefinedMenuItem::fullscreen(app, None)?],
    )?;
    Menu::with_items(app, &[&app_menu, &edit, &window])
}

fn main() {
    // Linux (incl. Steam Deck): WebKitGTK's DMA-BUF renderer shows a blank window on some GPUs and drivers
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.menu(|app| mac_menu(app)).on_menu_event(|app, ev| {
        if ev.id() == "quit" {
            let _ = app.emit("close-requested", ());
        }
    });
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(Arc::new(Terminals::default()))
        .manage(CloseGuard(AtomicBool::new(false)))
        .invoke_handler(tauri::generate_handler![
            list_shells, pty_spawn, pty_write, pty_resize, pty_kill,
            read_text, write_text, write_bytes, file_stamp,
            open_dialog, save_dialog, pick_folder, launch_files,
            toggle_fullscreen, set_title, quit_now,
            app_version, check_update, install_update
        ])
        .on_window_event(|window, event| {
            // ask the page first, so unsaved work is never lost on close
            if let WindowEvent::CloseRequested { api, .. } = event {
                let allowed = window.app_handle().state::<CloseGuard>().0.load(Ordering::SeqCst);
                if !allowed {
                    api.prevent_close();
                    let _ = window.emit("close-requested", ());
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running sus");
}
