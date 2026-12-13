import { useCallback, useEffect, useState } from "react";
import type { FontChoice } from "./fonts";

export type ThemeChoice = "slate" | "light" | "graphite" | "system";
export type FrameRate = 30 | 60;

export interface Settings {
  theme: ThemeChoice;
  font: FontChoice;
  frameRate: FrameRate;
  /** Null means the default Videos\Hapiy folder. */
  folder: string | null;
  systemAudio: { enabled: boolean; deviceId: string | null };
  /** Boost in dB, from 0 to 12, for microphones that record too quietly. */
  microphone: { enabled: boolean; deviceId: string | null; boostDb: number };
}

const STORAGE_KEY = "hapiy.settings";

const DEFAULTS: Settings = {
  theme: "slate",
  font: "segoe",
  frameRate: 60,
  folder: null,
  systemAudio: { enabled: true, deviceId: null },
  microphone: { enabled: true, deviceId: null, boostDb: 0 },
};

function load(): Settings {
  try {
    const stored = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}") as Partial<Settings>;
    return {
      ...DEFAULTS,
      ...stored,
      systemAudio: { ...DEFAULTS.systemAudio, ...stored.systemAudio },
      microphone: { ...DEFAULTS.microphone, ...stored.microphone },
    };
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
