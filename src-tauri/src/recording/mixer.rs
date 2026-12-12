use std::collections::{HashMap, VecDeque};

/// Builds the optional mixed track from the per-source tracks. Audio is only mixed once every
/// source has reached the same point, so the mix never drifts against the separate tracks.
pub struct Mixer {
    buffers: HashMap<usize, VecDeque<i16>>,
    mixed: u64,
}

impl Mixer {
    pub fn new(tracks: impl IntoIterator<Item = usize>) -> Self {
        Self {
            buffers: tracks.into_iter().map(|track| (track, VecDeque::new())).collect(),
            mixed: 0,
        }
    }

    pub fn push(&mut self, track: usize, samples: &[i16]) {
        if let Some(buffer) = self.buffers.get_mut(&track) {
            buffer.extend(samples);
        }
    }

    /// Returns the next mixed samples and the sample offset they start at.
    pub fn take(&mut self) -> Option<(u64, Vec<i16>)> {
        let ready = self.buffers.values().map(VecDeque::len).min()?;
        self.mix(ready)
    }

    /// Mixes whatever is left, treating sources that ended early as silent.
    pub fn finish(&mut self) -> Option<(u64, Vec<i16>)> {
        let longest = self.buffers.values().map(VecDeque::len).max()?;
        for buffer in self.buffers.values_mut() {
            buffer.resize(longest, 0);
        }
        self.mix(longest)
    }

    fn mix(&mut self, count: usize) -> Option<(u64, Vec<i16>)> {
        if count == 0 {
            return None;
        }
        let mut sum = vec![0i32; count];
        for buffer in self.buffers.values_mut() {
            for (total, sample) in sum.iter_mut().zip(buffer.drain(..count)) {
                *total += i32::from(sample);
            }
        }
        let start = self.mixed;
        self.mixed += count as u64;
        let samples = sum
            .into_iter()
            .map(|value| value.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16)
            .collect();
        Some((start, samples))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_for_every_source() {
        let mut mixer = Mixer::new([1, 2]);
        mixer.push(1, &[100, 100, 100, 100]);
        assert_eq!(mixer.take(), None);
        mixer.push(2, &[1, 2]);
        assert_eq!(mixer.take(), Some((0, vec![101, 102])));
        mixer.push(2, &[0, 0]);
        assert_eq!(mixer.take(), Some((2, vec![100, 100])));
    }

    #[test]
    fn clips_instead_of_wrapping() {
        let mut mixer = Mixer::new([1, 2]);
        mixer.push(1, &[i16::MAX, i16::MIN]);
        mixer.push(2, &[i16::MAX, i16::MIN]);
        assert_eq!(mixer.take(), Some((0, vec![i16::MAX, i16::MIN])));
    }

    #[test]
    fn finish_pads_sources_that_ended_early() {
        let mut mixer = Mixer::new([1, 2]);
        mixer.push(1, &[5, 5, 5]);
        mixer.push(2, &[1]);
        assert_eq!(mixer.take(), Some((0, vec![6])));
        assert_eq!(mixer.finish(), Some((1, vec![5, 5])));
    }

    #[test]
    fn ignores_sources_outside_the_mix() {
        let mut mixer = Mixer::new([1]);
        mixer.push(3, &[9, 9]);
        mixer.push(1, &[1]);
        assert_eq!(mixer.take(), Some((0, vec![1])));
    }
}
