use std::path::{Path, PathBuf};

use windows::Win32::System::SystemInformation::GetLocalTime;

use super::finalize::to_regular_mp4;

const PARTIAL_SUFFIX: &str = ".partial.mp4";

pub fn new_recording_path(folder: &Path) -> PathBuf {
    let time = unsafe { GetLocalTime() };
    let name = format!(
        "Hapiy {:04}-{:02}-{:02} {:02}-{:02}-{:02}.mp4",
        time.wYear, time.wMonth, time.wDay, time.wHour, time.wMinute, time.wSecond
    );
    unique_path(&folder.join(name))
}

pub fn unique_path(path: &Path) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let mut candidate = path.to_path_buf();
    let mut number = 2;
    while candidate.exists() || partial_path(&candidate).exists() {
        candidate = path.with_file_name(format!("{stem} ({number}).mp4"));
        number += 1;
    }
    candidate
}

pub fn partial_path(target: &Path) -> PathBuf {
    let stem = target.file_stem().unwrap_or_default().to_string_lossy();
    target.with_file_name(format!("{stem}{PARTIAL_SUFFIX}"))
}

pub fn target_for_partial(partial: &Path) -> PathBuf {
    let name = partial.file_name().unwrap_or_default().to_string_lossy();
    partial.with_file_name(format!("{}.mp4", name.trim_end_matches(PARTIAL_SUFFIX)))
}

pub fn partial_recordings(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.to_string_lossy().ends_with(PARTIAL_SUFFIX))
        .collect()
}

/// Converts the fragmented recording into a regular MP4. If that fails the fragmented file
/// is kept under the final name: it plays in most players, and the recording is never lost.
pub fn finish_recording(partial: &Path, target: &Path) -> PathBuf {
    match to_regular_mp4(partial, target) {
        Ok(()) => {
            let _ = std::fs::remove_file(partial);
        }
        Err(_) => {
            let _ = std::fs::remove_file(target);
            let _ = std::fs::rename(partial, target);
        }
    }
    target.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_names_round_trip() {
        let target = Path::new(r"C:\Videos\Hapiy\Hapiy 2026-12-12 10-00-00.mp4");
        let partial = partial_path(target);
        assert_eq!(partial, Path::new(r"C:\Videos\Hapiy\Hapiy 2026-12-12 10-00-00.partial.mp4"));
        assert_eq!(target_for_partial(&partial), target);
    }
}
