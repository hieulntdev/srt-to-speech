use rusty_leveldb::{Options, DB};
use std::{collections::BTreeMap, fs, path::Path};
use tauri::{AppHandle, Manager};

type Settings = BTreeMap<&'static str, String>;

#[tauri::command]
pub async fn preferences(app: AppHandle) -> Result<Settings, String> {
    let roaming = app.path().data_dir().map_err(|e| e.to_string())?;
    let path = roaming.join("srt-to-speech").join("Local Storage/leveldb");
    if !path.join("CURRENT").is_file() {
        return Ok(Settings::new());
    }
    let mut settings = read(&path).map_err(|e| e.to_string())?;
    settings
        .entry("srtts:theme")
        .or_insert_with(|| "light".into());
    Ok(settings)
}

fn read(path: &Path) -> Result<Settings, Box<dyn std::error::Error>> {
    // Opening a LevelDB can replay journals and compact tables. Only open a copy.
    let snapshot = tempfile::tempdir()?;
    for item in fs::read_dir(path)? {
        let item = item?;
        if item.file_type()?.is_file() && item.file_name() != "LOCK" {
            fs::copy(item.path(), snapshot.path().join(item.file_name()))?;
        }
    }
    let mut db = DB::open(
        snapshot.path(),
        Options {
            create_if_missing: false,
            ..Options::default()
        },
    )?;
    let mut result = Settings::new();
    for key in [
        "srtts:theme",
        "srtts:threads",
        "srtts:tts-model",
        "srtts:table-panel-width",
    ] {
        let encoded = format!("_file://\0\x01{key}");
        if let Some(value) = db.get(encoded.as_bytes()) {
            if let Some(bytes) = value.strip_prefix(&[1]) {
                result.insert(key, String::from_utf8(bytes.to_vec())?);
            }
        }
    }
    Ok(result)
}

#[test]
fn imports_only_preferences_without_writing_to_source() {
    let source = tempfile::tempdir().unwrap();
    let mut db = DB::open(source.path(), Options::default()).unwrap();
    db.put(b"_file://\0\x01srtts:theme", b"\x01light").unwrap();
    db.put(b"_file://\0\x01srtts:threads", b"\x016").unwrap();
    db.put(b"_file://\0\x01other", b"\x01secret").unwrap();
    db.flush().unwrap();
    drop(db);
    let original = fs::read(source.path().join("CURRENT")).unwrap();
    let values = read(source.path()).unwrap();
    assert_eq!(values.len(), 2);
    assert_eq!(values["srtts:theme"], "light");
    assert_eq!(values["srtts:threads"], "6");
    assert_eq!(fs::read(source.path().join("CURRENT")).unwrap(), original);
}
