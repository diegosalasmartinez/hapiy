use std::sync::Mutex;

/// Maps moments on the system clock to positions in the recording, leaving paused time out.
///
/// Audio packets carry the time they were captured and can arrive after a pause has ended,
/// so every pause is kept, not only a running total: a late packet from inside a pause is
/// still recognised and dropped.
pub struct Timebase {
    started_at: i64,
    pauses: Mutex<Pauses>,
}

#[derive(Default)]
struct Pauses {
    ended: Vec<(i64, i64)>,
    current: Option<i64>,
}

impl Timebase {
    pub fn new(started_at: i64) -> Self {
        Self { started_at, pauses: Mutex::default() }
    }

    pub fn pause(&self, at: i64) {
        let mut pauses = self.lock();
        if pauses.current.is_none() {
            pauses.current = Some(at);
        }
    }

    pub fn resume(&self, at: i64) {
        let mut pauses = self.lock();
        if let Some(start) = pauses.current.take() {
            pauses.ended.push((start, at.max(start)));
        }
    }

    pub fn is_paused(&self) -> bool {
        self.lock().current.is_some()
    }

    /// Where `moment` falls in the recording, or `None` when it falls inside a pause.
    pub fn position(&self, moment: i64) -> Option<i64> {
        let pauses = self.lock();
        if pauses.current.is_some_and(|start| moment >= start) {
            return None;
        }
        let mut removed = 0;
        for &(start, end) in &pauses.ended {
            if moment >= end {
                removed += end - start;
            } else if moment >= start {
                return None;
            }
        }
        Some(moment - self.started_at - removed)
    }

    /// Length of the recording so far; it stands still while paused.
    pub fn elapsed(&self, now: i64) -> i64 {
        let pauses = self.lock();
        let until = pauses.current.map_or(now, |start| start.min(now));
        let removed: i64 = pauses.ended.iter().filter(|(_, end)| *end <= until).map(|(start, end)| end - start).sum();
        until - self.started_at - removed
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Pauses> {
        self.pauses.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pauses_are_left_out() {
        let timebase = Timebase::new(1_000);
        timebase.pause(1_400);
        timebase.resume(2_000);
        assert_eq!(timebase.position(1_300), Some(300));
        assert_eq!(timebase.position(1_500), None);
        assert_eq!(timebase.position(2_100), Some(500));
        assert_eq!(timebase.elapsed(2_100), 500);
    }

    #[test]
    fn elapsed_stands_still_while_paused() {
        let timebase = Timebase::new(0);
        timebase.pause(700);
        assert!(timebase.is_paused());
        assert_eq!(timebase.elapsed(5_000), 700);
        assert_eq!(timebase.position(900), None);
        timebase.resume(5_000);
        assert_eq!(timebase.elapsed(5_200), 900);
    }

    #[test]
    fn repeated_pause_and_resume_are_ignored() {
        let timebase = Timebase::new(0);
        timebase.pause(100);
        timebase.pause(200);
        timebase.resume(300);
        timebase.resume(400);
        assert_eq!(timebase.elapsed(500), 300);
    }
}
