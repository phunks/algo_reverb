//! Per-user WAV browser preferences, independent of DAW session state.
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub fn settings_path() -> Option<PathBuf> {
    let env_path = |name: &str| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    let config = if cfg!(target_os = "macos") {
        env_path("HOME")?.join("Library/Application Support")
    } else if cfg!(windows) {
        env_path("APPDATA")?
    } else {
        env_path("XDG_CONFIG_HOME").or_else(|| env_path("HOME").map(|home| home.join(".config")))?
    };
    Some(config.join("Algo VN").join("last-wav-folder.txt"))
}

pub fn restore(settings: &Path) -> Option<PathBuf> {
    let folder = PathBuf::from(fs::read_to_string(settings).ok()?);
    folder.is_absolute().then_some(folder)
}

pub fn remember(settings: &Path, folder: &Path) -> io::Result<()> {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let text = folder
        .to_str()
        .filter(|_| folder.is_absolute())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Expected an absolute UTF-8 folder path",
            )
        })?;
    let parent = settings.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(parent)?;
    // Publish the full path at once, even when two DAW instances save concurrently.
    let (temporary, mut file) = loop {
        let id = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let path = parent.join(format!(".last-wav-folder-{}-{id}.tmp", std::process::id()));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => break (path, file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    let written = file.write_all(text.as_bytes());
    drop(file);
    let result = written.and_then(|()| fs::rename(&temporary, settings));
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}
