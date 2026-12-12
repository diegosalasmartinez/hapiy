import type { AudioDevice } from "./api";

export type TrackKind = "system" | "microphone" | "app";

export interface Track {
  key: string;
  kind: TrackKind;
  name: string;
  enabled: boolean;
  /** Device choices for system sound and microphone; app tracks follow the app. */
  devices?: AudioDevice[];
  device?: AudioDevice;
  executable?: string;
}

/** Audio tracks are numbered in list order, counting only the sources that will be recorded. */
export function trackNumbers(tracks: Track[]) {
  const numbers = new Map<string, number>();
  tracks.filter((track) => track.enabled).forEach((track, index) => numbers.set(track.key, index + 1));
  return numbers;
}

export function resolveDevice(devices: AudioDevice[], deviceId: string | null) {
  return devices.find((device) => device.id === deviceId) ?? devices.find((device) => device.isDefault) ?? devices[0];
}
