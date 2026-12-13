import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { type RecordingRequest, pauseRecording, resumeRecording, startRecording, stopRecording } from "./api";

export type RecorderPhase = "idle" | "starting" | "recording" | "paused" | "saving";

export type RecorderStatus =
  | { kind: "saved"; path: string }
  | { kind: "recovered"; path: string; count: number }
  | { kind: "error"; message: string; detail: string };

/** Recorded time, which stands still while paused. */
interface Clock {
  banked: number;
  runningSince: number | null;
}

const readClock = (clock: Clock) => clock.banked + (clock.runningSince === null ? 0 : Date.now() - clock.runningSince);

export function useRecorder(buildRequest: () => RecordingRequest | null) {
  const [phase, setPhase] = useState<RecorderPhase>("idle");
  const [elapsed, setElapsed] = useState(0);
  const [status, setStatus] = useState<RecorderStatus | null>(null);
  const clock = useRef<Clock>({ banked: 0, runningSince: null });
  const phaseRef = useRef(phase);
  phaseRef.current = phase;
  const buildRef = useRef(buildRequest);
  buildRef.current = buildRequest;

  useEffect(() => {
    if (phase !== "recording") return;
    const timer = window.setInterval(() => setElapsed(Math.floor(readClock(clock.current) / 1000)), 250);
    return () => window.clearInterval(timer);
  }, [phase]);

  const toggle = useCallback(async () => {
    if (phaseRef.current === "idle") {
      const request = buildRef.current();
      if (!request) return;
      setPhase("starting");
      setStatus(null);
      try {
        await startRecording(request);
        clock.current = { banked: 0, runningSince: Date.now() };
        setElapsed(0);
        setPhase("recording");
      } catch (error) {
        setStatus({ kind: "error", message: "Couldn't start recording", detail: String(error) });
        setPhase("idle");
      }
    } else if (phaseRef.current === "recording" || phaseRef.current === "paused") {
      setPhase("saving");
      try {
        setStatus({ kind: "saved", path: await stopRecording() });
      } catch (error) {
        setStatus({ kind: "error", message: "Couldn't save the recording", detail: String(error) });
      }
      setPhase("idle");
    }
  }, []);

  const togglePause = useCallback(async () => {
    const current = phaseRef.current;
    if (current !== "recording" && current !== "paused") return;
    const pausing = current === "recording";
    // The phase changes first so a second press cannot send the same request twice.
    phaseRef.current = pausing ? "paused" : "recording";
    try {
      if (pausing) {
        await pauseRecording();
        clock.current = { banked: readClock(clock.current), runningSince: null };
        setElapsed(Math.floor(clock.current.banked / 1000));
      } else {
        await resumeRecording();
        clock.current = { ...clock.current, runningSince: Date.now() };
      }
      setPhase(pausing ? "paused" : "recording");
    } catch (error) {
      phaseRef.current = current;
      setStatus({ kind: "error", message: pausing ? "Couldn't pause" : "Couldn't resume", detail: String(error) });
    }
  }, []);

  useEffect(() => {
    const unlistenRecord = listen("record-shortcut", () => toggle());
    const unlistenPause = listen("pause-shortcut", () => togglePause());
    return () => {
      unlistenRecord.then((stop) => stop());
      unlistenPause.then((stop) => stop());
    };
  }, [toggle, togglePause]);

  return { phase, elapsed, status, setStatus, toggle, togglePause };
}
