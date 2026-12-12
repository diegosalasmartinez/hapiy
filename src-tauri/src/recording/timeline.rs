use super::format::{CHANNELS, SAMPLE_RATE};

/// Packets that land within this distance of the expected position are appended as-is,
/// absorbing timestamp jitter without audible gaps or overlaps.
const TOLERANCE_FRAMES: u64 = SAMPLE_RATE as u64 / 100;

#[derive(Debug, PartialEq)]
pub struct Span {
    pub start_frame: u64,
    pub samples: Vec<i16>,
}

/// Keeps an audio track continuous from the start of the recording.
///
/// Loopback capture delivers nothing while the source is silent, and a device can stall or
/// disappear mid-recording. Gaps become silence and late duplicates are dropped, so every
/// track stays aligned with the video.
#[derive(Default)]
pub struct Timeline {
    written: u64,
}

impl Timeline {
    pub fn place(&mut self, position: Option<u64>, mut samples: Vec<i16>) -> Vec<Span> {
        let mut spans = Vec::new();
        let frames = samples.len() as u64 / u64::from(CHANNELS);
        let position = position.unwrap_or(self.written);

        if position > self.written + TOLERANCE_FRAMES {
            spans.extend(self.pad_to(position));
        } else if position + TOLERANCE_FRAMES < self.written {
            let overlap = self.written - position;
            if overlap >= frames {
                return spans;
            }
            samples.drain(..(overlap * u64::from(CHANNELS)) as usize);
        }

        let start_frame = self.written;
        self.written += samples.len() as u64 / u64::from(CHANNELS);
        if !samples.is_empty() {
            spans.push(Span { start_frame, samples });
        }
        spans
    }

    pub fn pad_to(&mut self, frame: u64) -> Option<Span> {
        if frame <= self.written {
            return None;
        }
        let start_frame = self.written;
        let silence = vec![0; ((frame - start_frame) * u64::from(CHANNELS)) as usize];
        self.written = frame;
        Some(Span { start_frame, samples: silence })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(count: usize, value: i16) -> Vec<i16> {
        vec![value; count * CHANNELS as usize]
    }

    #[test]
    fn appends_contiguous_packets() {
        let mut timeline = Timeline::default();
        assert_eq!(timeline.place(Some(0), frames(480, 1))[0].start_frame, 0);
        let next = timeline.place(Some(485), frames(480, 1));
        assert_eq!(next, vec![Span { start_frame: 480, samples: frames(480, 1) }]);
    }

    #[test]
    fn fills_gaps_with_silence() {
        let mut timeline = Timeline::default();
        let spans = timeline.place(Some(4_800), frames(480, 7));
        assert_eq!(spans[0], Span { start_frame: 0, samples: frames(4_800, 0) });
        assert_eq!(spans[1].start_frame, 4_800);
    }

    #[test]
    fn trims_packets_that_overlap_written_audio() {
        let mut timeline = Timeline::default();
        timeline.pad_to(9_600);
        let spans = timeline.place(Some(8_640), frames(1_920, 3));
        assert_eq!(spans, vec![Span { start_frame: 9_600, samples: frames(960, 3) }]);
        assert!(timeline.place(Some(0), frames(480, 3)).is_empty());
    }

    #[test]
    fn padding_never_moves_backwards() {
        let mut timeline = Timeline::default();
        timeline.pad_to(1_000);
        assert_eq!(timeline.pad_to(500), None);
    }
}
