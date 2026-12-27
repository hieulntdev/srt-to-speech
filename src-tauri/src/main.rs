#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod job;
mod preferences;
use job::{Action, Job, Project};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{Child, ChildStdin},
    sync::{Condvar, Mutex},
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow, WindowEvent};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

#[derive(Default)]
struct Session {
    subtitle: PathBuf,
    voice: PathBuf,
    output: PathBuf,
    active: Option<Active>,
    closing: bool,
    owned: HashMap<PathBuf, Option<String>>,
    presets: Vec<Preset>,
    cache: PathBuf,
    previews: HashSet<String>,
    archived: HashSet<String>,
    archive: PathBuf,
}

struct Active {
    action: Action,
    stdin: Option<ChildStdin>,
    cancelled: Option<Instant>,
}

#[derive(Default)]
struct Host {
    session: Mutex<Session>,
    finished: Condvar,
}

#[derive(Serialize)]
struct Subtitle {
    path: PathBuf,
    content: String,
}

#[derive(Clone, Deserialize, Serialize)]
struct Preset {
    id: String,
    label: String,
}

#[tauri::command]
async fn list_presets(app: AppHandle, host: State<'_, Host>) -> Result<Vec<Preset>, String> {
    let cached = host.session.lock().unwrap().presets.clone();
    if !cached.is_empty() {
        return Ok(cached);
    }
    let mut command = job::worker(&app, "vieneu")?;
    let output = tauri::async_runtime::spawn_blocking(move || {
        command
            .arg("--list-presets")
            .stdin(std::process::Stdio::null())
            .env_remove("SRT_TO_SPEECH_MANAGED_WORKER")
            .output()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    let presets: Vec<Preset> = serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    if presets.is_empty() || presets.iter().any(|p| p.id.trim().is_empty()) {
        return Err("No valid VieNeu preset voices found.".into());
    }
    host.session.lock().unwrap().presets = presets.clone();
    Ok(presets)
}

#[tauri::command]
async fn open_srt(
    window: WebviewWindow,
    host: State<'_, Host>,
) -> Result<Option<Subtitle>, String> {
    let result = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Select SRT subtitle file")
        .add_filter("SubRip Subtitle", &["srt"])
        .blocking_pick_file();
    let Some(file) = result else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    job::check_path(&path, Some("srt"))?;
    let bytes = fs::read(&path).map_err(|e| e.to_string())?;
    let content = String::from_utf8_lossy(&bytes).into_owned();
    host.session.lock().unwrap().subtitle = path.clone();
    Ok(Some(Subtitle { path, content }))
}

#[tauri::command]
async fn open_voice(
    window: WebviewWindow,
    host: State<'_, Host>,
) -> Result<Option<PathBuf>, String> {
    let result = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Select MP3 voice sample")
        .add_filter("MP3 Audio", &["mp3"])
        .blocking_pick_file();
    let Some(file) = result else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    job::check_path(&path, Some("mp3"))?;
    host.session.lock().unwrap().voice = path.clone();
    Ok(Some(path))
}

#[tauri::command]
async fn select_output(
    window: WebviewWindow,
    host: State<'_, Host>,
) -> Result<Option<PathBuf>, String> {
    let result = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Select output project folder")
        .blocking_pick_folder();
    let Some(file) = result else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    job::check_path(&path, None)?;
    host.session.lock().unwrap().output = path.clone();
    Ok(Some(path))
}

fn publish(app: &AppHandle, event: Value) {
    let _ = app.emit_to("main", "backend:event", event);
}

fn stream(app: AppHandle, reader: impl Read) {
    for line in BufReader::new(reader).split(b'\n') {
        let Ok(bytes) = line else { break };
        let line = String::from_utf8_lossy(&bytes);
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some(payload) = line.strip_prefix("SRT_TO_SPEECH_EVENT ") else {
            publish(&app, json!({"type":"log","message":line}));
            continue;
        };
        let event: Value = match serde_json::from_str(payload) {
            Ok(value) => value,
            Err(err) => {
                publish(
                    &app,
                    json!({"type":"log","message":format!("Invalid backend event: {err}")}),
                );
                continue;
            }
        };
        let host = app.state::<Host>();
        let mut session = host.session.lock().unwrap();
        if event["type"] == "complete" {
            if let Some(entries) = event["entries"].as_array() {
                session.archived = entries
                    .iter()
                    .filter_map(|entry| entry["audio_filename"].as_str().map(String::from))
                    .collect();
            }
        } else if event["type"] == "segment_result" && event["status"] == "success" {
            if let Some(name) = event["audio_filename"].as_str() {
                session.previews.insert(name.into());
            }
        }
        drop(session);
        publish(&app, event);
    }
}

fn supervise(app: AppHandle, mut child: Child, action: Action, retry: bool) {
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let out_app = app.clone();
    let err_app = app.clone();
    let out = thread::spawn(move || stream(out_app, stdout));
    let err = thread::spawn(move || stream(err_app, stderr));
    let host = app.state::<Host>();
    let exit = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Err(error) => break Err(error),
            Ok(None) => {}
        }
        let cancelled = host
            .session
            .lock()
            .unwrap()
            .active
            .as_ref()
            .and_then(|a| a.cancelled);
        if cancelled.is_some_and(|t| t.elapsed() >= Duration::from_secs(5)) {
            let _ = child.kill();
        }
        thread::sleep(Duration::from_millis(40));
    };
    let _ = out.join();
    let _ = err.join();
    let mut session = host.session.lock().unwrap();
    session.active = None;
    let prefix = action.prefix();
    if let Err(error) = &exit {
        publish(
            &app,
            json!({"type":format!("{prefix}_error"),"message":error.to_string()}),
        );
    }
    publish(
        &app,
        json!({"type":format!("{prefix}_exit"),"code":exit.ok().and_then(|s|s.code()),"signal":null,"retry":retry}),
    );
    host.finished.notify_all();
}

#[tauri::command]
async fn run_job(
    app: AppHandle,
    host: State<'_, Host>,
    action: Action,
    job: Job,
) -> Result<Project, String> {
    let mut session = host.session.lock().unwrap();
    if session.active.is_some() || session.closing {
        return Err("A synthesis process is already running.".into());
    }
    if session.subtitle != job.subtitle_path
        || session.output != job.output_path
        || (job.preset_id.is_none() && session.voice != job.voice_path)
    {
        return Err("Select the input files and output folder first.".into());
    }
    if let Some(id) = &job.preset_id {
        if !session.presets.iter().any(|p| &p.id == id) {
            return Err("VieNeu preset unavailable. Select a voice again.".into());
        }
    }
    let project = job.project()?;
    let mut command = job.command(&app, action, &project)?;
    let cache = &project.state_directory;
    let owned = session.owned.contains_key(cache);
    let fresh = action == Action::Start && !job.retry;
    if !fresh && session.owned.get(cache) != Some(&job.preset_id) {
        return Err("No current build for this configuration.".into());
    }
    job::prepare_cache(cache, owned, fresh)?;
    if fresh {
        session.owned.insert(cache.clone(), job.preset_id);
        session.previews.clear();
        session.archived.clear();
        session.cache = cache.join("audio_cache");
        session.archive = project.destination.clone();
    }
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    session.active = Some(Active {
        action,
        stdin: child.stdin.take(),
        cancelled: None,
    });
    thread::spawn(move || supervise(app, child, action, job.retry));
    Ok(project)
}

fn stop(host: &Host, shutdown: bool) -> bool {
    let mut session = host.session.lock().unwrap();
    if shutdown {
        session.closing = true;
    }
    if let Some(active) = &mut session.active {
        if !shutdown && !matches!(active.action, Action::Start | Action::Retry) {
            return false;
        }
        active.stdin.take();
        active.cancelled.get_or_insert_with(Instant::now);
        while session.active.is_some() {
            session = host.finished.wait(session).unwrap();
        }
    } else if !shutdown {
        return false;
    }
    if shutdown {
        for path in session.owned.keys() {
            if path.exists() {
                if let Err(error) = fs::remove_dir_all(path) {
                    eprintln!("Cannot clean retry directory: {error}");
                }
            }
        }
    }
    true
}

#[tauri::command]
async fn cancel(host: State<'_, Host>) -> Result<bool, String> {
    Ok(stop(&host, false))
}

fn safe_wav(name: &str) -> bool {
    !name.contains([':', '/', '\\', '\0'])
        && Path::new(name)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("wav"))
}

#[tauri::command]
async fn preview(
    app: AppHandle,
    host: State<'_, Host>,
    filename: String,
) -> Result<tauri::ipc::Response, String> {
    let session = host.session.lock().unwrap();
    if !safe_wav(&filename) || session.closing {
        return Err("Invalid audio preview.".into());
    }
    let file = session.cache.join(&filename);
    if session.previews.contains(&filename) && file.is_file() {
        if file
            .canonicalize()
            .ok()
            .and_then(|p| p.parent().map(PathBuf::from))
            != session.cache.canonicalize().ok()
        {
            return Err("Invalid audio preview.".into());
        }
        return fs::read(file)
            .map(tauri::ipc::Response::new)
            .map_err(|e| e.to_string());
    }
    if !session.archived.contains(&filename) {
        return Err("Invalid audio preview.".into());
    }
    let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let mut command = job::worker(&app, "vieneu")?;
    let result = command
        .arg("--extract-preview")
        .arg("--archive")
        .arg(&session.archive)
        .arg("--filename")
        .arg(&filename)
        .arg("--preview-dir")
        .arg(tmp.path())
        .stdin(std::process::Stdio::null())
        .env_remove("SRT_TO_SPEECH_MANAGED_WORKER")
        .output()
        .map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).into_owned());
    }
    fs::read(tmp.path().join(filename))
        .map(tauri::ipc::Response::new)
        .map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Host::default())
        .invoke_handler(tauri::generate_handler![
            open_srt,
            open_voice,
            list_presets,
            select_output,
            run_job,
            cancel,
            preview,
            preferences::preferences
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let app = window.app_handle().clone();
                thread::spawn(move || {
                    let host = app.state::<Host>();
                    let confirm = host
                        .session
                        .lock()
                        .unwrap()
                        .active
                        .as_ref()
                        .is_some_and(|a| matches!(a.action, Action::Start | Action::Retry));
                    if confirm
                        && !app
                            .dialog()
                            .message("Audio is still being generated. Exit and stop processing?")
                            .title("Creating audio")
                            .kind(MessageDialogKind::Warning)
                            .buttons(MessageDialogButtons::YesNo)
                            .blocking_show()
                    {
                        return;
                    }
                    stop(&host, true);
                    app.exit(0);
                });
            }
        })
        .run(tauri::generate_context!())
        .expect("Unable to start srt-to-speech");
}

#[test]
fn preview_rejects_paths() {
    assert!(safe_wav("Giọng đọc.WAV"));
    for name in ["../file.wav", "C:\\file.wav", "file.wav:stream", "file.mp3"] {
        assert!(!safe_wav(name));
    }
}
