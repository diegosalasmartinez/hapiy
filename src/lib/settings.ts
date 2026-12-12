import { useCallback, useEffect, useState } from "react";

export type ThemeChoice = "slate" | "light" | "graphite" | "system";
export type FrameRate = 30 | 60;
export type Container = "mp4" | "mkv";

export interface Settings {
  theme: ThemeChoice;
  frameRate: FrameRate;
  container: Container;
  mixedTrack: boolean;
  /** Null means the default Videos\Hapiy folder. */
  folder: string | null;
  systemAudio: { enabled: boolean; deviceId: string | null };
  microphone: { enabled: boolean; deviceId: string | null };
}

const STORAGE_KEY = "hapiy.settings";

const DEFAULTS: Settings = {
  theme: "slate",
  frameRate: 60,
  container: "mp4",
  mixedTrack: false,
  folder: null,
  systemAudio: { enabled: true, deviceId: null },
  microphone: { enabled: true, deviceId: null },
};

function load(): Settings {
  try {
    const stored = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}") as Partial<Settings>;
    return { ...DEFAULTS, ...stored };
  } catch {
    return DEFAULTS;
  }
}

export function useSettings() {
  const [settings, setSettings] = useState(load);

  useEffect(() => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
  }, [settings]);

  const update = useCallback((patch: Partial<Settings>) => {
    setSettings((current) => ({ ...current, ...patch }));
  }, []);

  return [settings, update] as const;
}
