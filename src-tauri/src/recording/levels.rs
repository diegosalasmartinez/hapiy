use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde::Deserialize;
use tauri::{AppHandle, Emitter, State};

use super::audio_source::Capture;
use super::session::SourceRequest;
use crate::com::ComGuard;
use crate::error::{Error, Result, blocking};

const INTERVAL: Duration = Duration::from_millis(50);

#[derive(Deserialize)]
pub struct WatchedSource {
    key: String,
    source: SourceRequest,
}

/// Measures the enabled sources so their level shows before and during a recording. It uses
/// its own capture streams, which Windows allows next to the ones a recording opens.
#[derive(Default)]
pub struct LevelMeter(Arc<Mutex<Option<Watch>>>);

struct Watch {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Replaces the measured sources; an empty list stops measuring. Emits `audio-levels` with the
/// peak of each source, from 0 to 1, every 50 ms.
#[tauri::command]
pub async fn watch_levels(app: AppHandle, meter: State<'_, LevelMeter>, sources: Vec<WatchedSource>) -> Result<()> {
    let slot = meter.0.clone();
    blocking(move || {
        let mut current = slot.lock().map_err(|_| Error::Task)?;
        *current = None;
        if sources.is_empty() {
            return Ok(());
        }
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = stop.clone();
        let thread = thread::Builder::new()
            .name("levels".into())
            .spawn(move || watch(app, sources, thread_stop))?;
        *current = Some(Watch { stop, thread: Some(thread) });
        Ok(())
    })
    .await
}

fn watch(app: AppHandle, sources: Vec<WatchedSource>, stop: Arc<AtomicBool>) {
    let _com = ComGuard::new();
    // A source that cannot be opened simply shows no level; starting a recording reports why.
    let captures: Vec<(String, Capture)> = sources
        .into_iter()
        .filter_map(|watched| Capture::open(&watched.source.kind()).ok().map(|capture| (watched.key, capture)))
        .collect();

    while !stop.load(Ordering::SeqCst) {
        thread::sleep(INTERVAL);
        let levels: HashMap<&str, f32> = captures
            .iter()
            .map(|(key, capture)| {
                let mut peak = 0u16;
                let _ = capture.drain(|_, samples| {
                    peak = samples.iter().fold(peak, |loudest, sample| loudest.max(sample.unsigned_abs()));
                });
                (key.as_str(), f32::from(peak) / 32768.0)
            })
            .collect();
        let _ = app.emit("audio-levels", levels);
    }
}
