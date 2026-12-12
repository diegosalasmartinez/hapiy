import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { type RecordingRequest, startRecording, stopRecording } from "./api";

export type RecorderPhase = "idle" | "starting" | "recording" | "saving";

export type RecorderStatus =
  | { kind: "saved"; path: string }
  | { kind: "recovered"; path: string; count: number }
  | { kind: "error"; message: string; detail: string };

export function useRecorder(buildRequest: () => RecordingRequest | null) {
  const [phase, setPhase] = useState<RecorderPhase>("idle");
  const [startedAt, setStartedAt] = useState(0);
  const [elapsed, setElapsed] = useState(0);
  const [status, setStatus] = useState<RecorderStatus | null>(null);
  const phaseRef = useRef(phase);
  phaseRef.current = phase;
  const buildRef = useRef(buildRequest);
  buildRef.current = buildRequest;

  useEffect(() => {
    if (phase !== "recording") return;
    const timer = window.setInterval(() => setElapsed(Math.floor((Date.now() - startedAt) / 1000)), 250);
    return () => window.clearInterval(timer);
  }, [phase, startedAt]);

  const toggle = useCallback(async () => {
    if (phaseRef.current === "idle") {
      const request = buildRef.current();
      if (!request) return;
      setPhase("starting");
      setStatus(null);
      try {
        await startRecording(request);
        setStartedAt(Date.now());
        setElapsed(0);
        setPhase("recording");
      } catch (error) {
        setStatus({ kind: "error", message: "Couldn't start recording", detail: String(error) });
        setPhase("idle");
      }
    } else if (phaseRef.current === "recording") {
      setPhase("saving");
      try {
        setStatus({ kind: "saved", path: await stopRecording() });
      } catch (error) {
        setStatus({ kind: "error", message: "Couldn't save the recording", detail: String(error) });
      }
      setPhase("idle");
    }
  }, []);

  useEffect(() => {
    const unlisten = listen("record-shortcut", () => toggle());
    return () => {
      unlisten.then((stop) => stop());
    };
  }, [toggle]);

  return { phase, elapsed, status, setStatus, toggle };
}
