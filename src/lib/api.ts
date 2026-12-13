import { invoke } from "@tauri-apps/api/core";

export interface MonitorInfo {
  id: number;
  name: string;
  width: number;
  height: number;
  refreshRate: number;
  isPrimary: boolean;
}

export interface AudioDevice {
  id: string;
  name: string;
  isDefault: boolean;
}

export interface AudioDevices {
  outputs: AudioDevice[];
  inputs: AudioDevice[];
}

export interface AudioApp {
  pid: number;
  name: string;
  executable: string;
}

export const listMonitors = () => invoke<MonitorInfo[]>("list_monitors");

export const monitorPreview = (id: number, maxWidth: number) =>
  invoke<string>("monitor_preview", { id, maxWidth });

export const listAudioDevices = () => invoke<AudioDevices>("list_audio_devices");

export const listAudioApps = () => invoke<AudioApp[]>("list_audio_apps");

export const defaultOutputFolder = () => invoke<string>("default_output_folder");

export const openFolder = (path: string) => invoke<void>("open_folder", { path });

export interface TitleBarColors {
  dark: boolean;
  caption: string;
  text: string;
  border: string;
}

export const applyWindowTheme = (colors: TitleBarColors) => invoke<void>("apply_window_theme", { colors });

export type SourceRequest =
  | { kind: "system"; deviceId: string | null }
  | { kind: "microphone"; deviceId: string | null; boostDb?: number }
  | { kind: "app"; pid: number };

export interface RecordingRequest {
  monitorId: number;
  frameRate: number;
  folder: string;
  sources: SourceRequest[];
}

export const startRecording = (request: RecordingRequest) => invoke<void>("start_recording", { request });

export const stopRecording = () => invoke<string>("stop_recording");

export const pauseRecording = () => invoke<void>("pause_recording");

export const resumeRecording = () => invoke<void>("resume_recording");

export const recoverRecordings = (folder: string) => invoke<string[]>("recover_recordings", { folder });

export interface WatchedSource {
  key: string;
  source: SourceRequest;
}

/** Replaces the sources whose level is measured; an empty list stops measuring. */
export const watchLevels = (sources: WatchedSource[]) => invoke<void>("watch_levels", { sources });
