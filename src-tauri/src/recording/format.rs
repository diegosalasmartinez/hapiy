//! Every audio source is converted to one format so tracks can be mixed and encoded alike.

use super::clock::TICKS_PER_SECOND;

pub const SAMPLE_RATE: u32 = 48_000;
pub const CHANNELS: u16 = 2;
pub const BITS_PER_SAMPLE: u16 = 16;
pub const BLOCK_ALIGN: u16 = CHANNELS * BITS_PER_SAMPLE / 8;

pub fn frames_to_ticks(frames: u64) -> i64 {
    (u128::from(frames) * TICKS_PER_SECOND as u128 / u128::from(SAMPLE_RATE)) as i64
}

pub fn ticks_to_frames(ticks: i64) -> u64 {
    (i128::from(ticks.max(0)) * i128::from(SAMPLE_RATE) / i128::from(TICKS_PER_SECOND)) as u64
}
