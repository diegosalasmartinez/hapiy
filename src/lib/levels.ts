import { listen } from "@tauri-apps/api/event";

type Listener = (peak: number) => void;

const listeners = new Map<string, Set<Listener>>();
let listening = false;

function listenOnce() {
  if (listening) return;
  listening = true;
  listen<Record<string, number>>("audio-levels", ({ payload }) => {
    for (const [key, subscribers] of listeners) {
      const peak = payload[key] ?? 0;
      for (const listener of subscribers) listener(peak);
    }
  });
}

/** Calls `listener` with the source's peak, from 0 to 1, every time the backend measures it. */
export function subscribeLevel(key: string, listener: Listener) {
  listenOnce();
  const subscribers = listeners.get(key) ?? new Set();
  subscribers.add(listener);
  listeners.set(key, subscribers);
  return () => {
    subscribers.delete(listener);
    if (subscribers.size === 0) listeners.delete(key);
  };
}

const FLOOR_DB = -60;

/** Position on a decibel scale, so quiet speech still moves the meter. */
export function meterPercent(peak: number) {
  if (peak <= 0) return 0;
  const db = 20 * Math.log10(peak);
  return Math.min(100, Math.max(0, ((db - FLOOR_DB) / -FLOOR_DB) * 100));
}

/** Peaks this close to full scale are clipping: the audio is distorted. */
export const CLIP_PEAK = 0.99;
