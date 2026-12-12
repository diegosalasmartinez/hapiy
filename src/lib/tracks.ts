import type { AudioDevice, SourceRequest } from "./api";

export type TrackKind = "system" | "microphone" | "app";

export interface Track {
  key: string;
  kind: TrackKind;
  name: string;
  enabled: boolean;
  /** What the backend captures for this track. */
  source: SourceRequest;
  /** Device choices for system sound and microphone; app tracks follow the app. */
  devices?: AudioDevice[];
  device?: AudioDevice;
  executable?: string;
  /** Microphone boost in dB. */
  boostDb?: number;
}

/**
 * With more than one source, track 1 holds all the audio mixed so that players that only
 * play the first track still play everything. Sources follow in list order.
 */
export function hasMixedTrack(tracks: Track[]) {
  return tracks.filter((track) => track.enabled).length > 1;
}

export function trackNumbers(tracks: Track[]) {
  const first = hasMixedTrack(tracks) ? 2 : 1;
  const numbers = new Map<string, number>();
  tracks.filter((track) => track.enabled).forEach((track, index) => numbers.set(track.key, first + index));
  return numbers;
}

export function resolveDevice(devices: AudioDevice[], deviceId: string | null) {
  return devices.find((device) => device.id === deviceId) ?? devices.find((device) => device.isDefault) ?? devices[0];
}
