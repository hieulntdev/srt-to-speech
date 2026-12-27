use serde::{Deserialize, Serialize};
use std::{
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tauri::{AppHandle, Manager};

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Start,
    Retry,
    Package,
    Validate,
}

impl Action {
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Start => "process",
            Self::Retry => "retry",
            Self::Package => "package",
            Self::Validate => "validate",
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub subtitle_path: PathBuf,
    pub voice_path: PathBuf,
    #[serde(default)]
    pub preset_id: Option<String>,
    pub output_path: PathBuf,
    tts_model: String,
    melo_language: String,
    melo_speaker: String,
    #[serde(default)]
    pub retry: bool,
    #[serde(default)]
    validate_content: bool,
    workers: Option<u16>,
    position: Option<usize>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub destination: PathBuf,
    pub state_directory: PathBuf,
}

pub fn check_path(path: &Path, extension: Option<&str>) -> Result<(), String> {
    if !path.is_absolute()
        || path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("Expected an absolute path.".into());
    }
    match extension {
        Some(ext)
            if path.is_file()
                && path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case(ext)) =>
        {
            Ok(())
        }
        None if path.is_dir() => Ok(()),
        _ => Err(format!(
            "Invalid or missing file or folder: {}",
            path.display()
        )),
    }
}

impl Job {
    pub fn project(&self) -> Result<Project, String> {
        check_path(&self.subtitle_path, Some("srt"))?;
        check_path(&self.output_path, None)?;
        let suffix = match self.tts_model.as_str() {
            "vieneu" => {
                if let Some(id) = &self.preset_id {
                    if id.trim().is_empty() {
                        return Err("Select a valid VieNeu preset voice.".into());
                    }
                } else {
                    check_path(&self.voice_path, Some("mp3"))?;
                }
                ".retry".to_string()
            }
            "melotts" => {
                if self.preset_id.is_some() {
                    return Err("VieNeu presets require VieNeu-TTS v3 Turbo.".into());
                }
                let valid = match self.melo_language.as_str() {
                    "EN" => matches!(
                        self.melo_speaker.as_str(),
                        "EN-US" | "EN-BR" | "EN_INDIA" | "EN-AU" | "EN-Default"
                    ),
                    "ES" | "FR" | "ZH" | "JP" | "KR" => self.melo_language == self.melo_speaker,
                    _ => false,
                };
                if !valid {
                    return Err("Unsupported MeloTTS language or speaker.".into());
                }
                format!(
                    ".melotts.{}.{}.retry",
                    self.melo_language, self.melo_speaker
                )
            }
            _ => return Err("Unsupported TTS model.".into()),
        };
        let name = self
            .subtitle_path
            .file_stem()
            .ok_or("Missing subtitle name")?;
        let mut destination = self.output_path.join(name).into_os_string();
        destination.push(".zsp");
        let mut state = destination.clone();
        state.push(suffix);
        Ok(Project {
            destination: destination.into(),
            state_directory: state.into(),
        })
    }

    pub fn command(
        &self,
        app: &AppHandle,
        action: Action,
        project: &Project,
    ) -> Result<Command, String> {
        let synth = matches!(action, Action::Start | Action::Retry);
        let model = if synth { &self.tts_model } else { "vieneu" };
        let mut cmd = worker(app, model)?;
        match action {
            Action::Start => {
                let workers = self
                    .workers
                    .filter(|n| (2..=6).contains(n))
                    .ok_or("Invalid processor count.")?;
                cmd.arg("--output")
                    .arg(&project.destination)
                    .arg("--workers")
                    .arg(workers.to_string());
            }
            Action::Retry => {
                cmd.args(["--regenerate", "--position"]).arg(
                    self.position
                        .ok_or("Invalid subtitle position.")?
                        .to_string(),
                );
            }
            Action::Package => {
                cmd.arg("--package-only")
                    .arg("--output")
                    .arg(&project.destination);
            }
            Action::Validate => {
                cmd.arg("--validate-only");
            }
        }
        if action != Action::Package {
            cmd.arg("--subtitle").arg(&self.subtitle_path);
        }
        if synth {
            if let Some(id) = &self.preset_id {
                cmd.arg(format!("--preset-id={id}"));
            } else if model == "vieneu" {
                cmd.arg("--voice").arg(&self.voice_path);
            }
            cmd.args(["--tts-model", model]);
            if model == "melotts" {
                cmd.args([
                    "--melo-language",
                    &self.melo_language,
                    "--melo-speaker",
                    &self.melo_speaker,
                ]);
            }
            if self.validate_content {
                cmd.arg("--validate-content");
            }
        }
        cmd.arg("--state-dir")
            .arg(&project.state_directory)
            .arg("--json-events");
        Ok(cmd)
    }
}

pub fn worker(app: &AppHandle, model: &str) -> Result<Command, String> {
    let root = app.path().resource_dir().map_err(|e| e.to_string())?;
    let (entry, python, ffmpeg, nltk) =
        if cfg!(debug_assertions) && !root.join("backend/backend_entry.py").exists() {
            let source = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
            let (key, folder) = if model == "melotts" {
                ("SRT_TO_SPEECH_MELOTTS_PYTHON", "build/deps/melotts")
            } else {
                ("SRT_TO_SPEECH_PYTHON", "build/deps/vieneu")
            };
            let python = std::env::var_os(key)
                .map(PathBuf::from)
                .unwrap_or_else(|| source.join(folder).join("Scripts/python.exe"));
            let ffmpeg = std::env::var_os("SRT_TO_SPEECH_FFMPEG")
                .map(PathBuf::from)
                .or_else(|| {
                    std::env::split_paths(&std::env::var_os("PATH")?)
                        .map(|dir| dir.join("ffmpeg.exe"))
                        .find(|p| p.is_absolute() && p.is_file())
                })
                .ok_or("FFmpeg not found.")?;
            (
                source.join("backend_entry.py"),
                python,
                ffmpeg,
                source.join("build/deps/nltk_data"),
            )
        } else {
            (
                root.join("backend/backend_entry.py"),
                root.join("runtime").join(model).join("python.exe"),
                root.join("tools/ffmpeg.exe"),
                root.join("nltk_data"),
            )
        };
    for path in [&entry, &python, &ffmpeg] {
        if !path.is_absolute() || !path.is_file() {
            return Err(format!("Missing runtime: {}", path.display()));
        }
    }
    if !python
        .file_name()
        .is_some_and(|f| f.eq_ignore_ascii_case("python.exe"))
        || python
            .components()
            .any(|c| c.as_os_str().eq_ignore_ascii_case("WindowsApps"))
        || !ffmpeg
            .file_name()
            .is_some_and(|f| f.eq_ignore_ascii_case("ffmpeg.exe"))
    {
        return Err("Invalid runtime executable.".into());
    }
    let mut cmd = Command::new(python);
    cmd.arg(&entry)
        .current_dir(entry.parent().unwrap())
        .env_remove("PYTHONHOME")
        .env_remove("PYTHONPATH")
        .env("PYTHONUTF8", "1")
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONNOUSERSITE", "1")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("SRT_TO_SPEECH_FFMPEG", ffmpeg)
        .env("NLTK_DATA", nltk)
        .env("SRT_TO_SPEECH_MANAGED_WORKER", "1")
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    Ok(cmd)
}

// A fresh run may only clear a directory owned by this session.
pub fn prepare_cache(path: &Path, owned: bool, fresh: bool) -> Result<(), String> {
    if let Ok(meta) = fs::symlink_metadata(path) {
        use std::os::windows::fs::MetadataExt;
        if !meta.is_dir() || meta.file_attributes() & 0x400 != 0 {
            return Err("Invalid retry directory.".into());
        }
        if fresh {
            if owned {
                fs::remove_dir_all(path).map_err(|e| e.to_string())?;
            } else {
                let mut backup = path.as_os_str().to_owned();
                backup.push(format!(".backup-{}", std::process::id()));
                fs::rename(path, backup).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_specific_paths_preserve_multidot_and_unicode_names() {
        let root = tempfile::tempdir().unwrap();
        let subtitle = root.path().join("Phụ đề.01.SRT");
        let voice = root.path().join("Giọng.MP3");
        fs::write(&subtitle, "").unwrap();
        fs::write(&voice, "").unwrap();
        let mut job = Job {
            subtitle_path: subtitle,
            voice_path: voice,
            preset_id: None,
            output_path: root.path().into(),
            tts_model: "vieneu".into(),
            melo_language: "EN".into(),
            melo_speaker: "EN-US".into(),
            retry: false,
            validate_content: false,
            workers: Some(4),
            position: None,
        };
        let project = job.project().unwrap();
        assert_eq!(project.destination, root.path().join("Phụ đề.01.zsp"));
        assert_eq!(
            project.state_directory,
            root.path().join("Phụ đề.01.zsp.retry")
        );
        job.voice_path.clear();
        assert!(job.project().is_err());
        job.preset_id = Some("Giọng".into());
        assert!(job.project().is_ok());
        job.preset_id = Some("".into());
        assert!(job.project().is_err());
        job.tts_model = "melotts".into();
        assert!(job.project().is_err());
        job.preset_id = None;
        assert_eq!(
            job.project().unwrap().state_directory,
            root.path().join("Phụ đề.01.zsp.melotts.EN.EN-US.retry")
        );
        job.melo_speaker = "../invalid".into();
        assert!(job.project().is_err());
    }

    #[test]
    fn fresh_run_preserves_an_existing_retry_cache() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("a.zsp.retry");
        fs::create_dir(&path).unwrap();
        fs::write(path.join("entries.jsonl"), "old").unwrap();
        prepare_cache(&path, false, true).unwrap();
        assert!(!path.exists());
        let backup = root
            .path()
            .join(format!("a.zsp.retry.backup-{}", std::process::id()));
        assert_eq!(
            fs::read_to_string(backup.join("entries.jsonl")).unwrap(),
            "old"
        );
    }
}
