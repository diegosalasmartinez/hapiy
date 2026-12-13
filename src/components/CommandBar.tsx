import type { ReactNode } from "react";
import type { RecorderPhase, RecorderStatus } from "../lib/recorder";
import { CheckIcon, SettingsIcon } from "./Icons";

export const RECORD_SHORTCUT = ["Ctrl", "Alt", "R"];
export const PAUSE_SHORTCUT = ["Ctrl", "Alt", "P"];

const SHORTCUT_TEXT = RECORD_SHORTCUT.join("+");
const PAUSE_SHORTCUT_TEXT = PAUSE_SHORTCUT.join("+");

const RECORD_LABELS: Record<RecorderPhase, string> = {
  idle: "Record",
  starting: "Starting…",
  recording: "Stop",
  paused: "Stop",
  saving: "Saving…",
};

const fileName = (path: string) => path.split("\\").pop() ?? path;

interface CommandBarProps {
  phase: RecorderPhase;
  canRecord: boolean;
  elapsed: string;
  status: RecorderStatus | null;
  folderLabel: string;
  fileDetails: ReactNode;
  settingsOpen: boolean;
  onToggleRecording: () => void;
  onTogglePause: () => void;
  onRevealFile: (path: string) => void;
  onOpenFolder: () => void;
  onToggleSettings: () => void;
}

export function CommandBar({
  phase,
  canRecord,
  elapsed,
  status,
  folderLabel,
  fileDetails,
  settingsOpen,
  onToggleRecording,
  onTogglePause,
  onRevealFile,
  onOpenFolder,
  onToggleSettings,
}: CommandBarProps) {
  const busy = phase === "starting" || phase === "saving";
  const live = phase === "recording" || phase === "paused";
  const pauseLabel = phase === "paused" ? "Resume" : "Pause";

  return (
    <footer className="command-bar">
      <button
        type="button"
        className="button record"
        disabled={busy || (phase === "idle" && !canRecord)}
        title={`${RECORD_LABELS[phase]} (${SHORTCUT_TEXT})`}
        onClick={onToggleRecording}
      >
        {RECORD_LABELS[phase]}
      </button>
      {live && (
        <button
          type="button"
          className="button pause"
          title={`${pauseLabel} (${PAUSE_SHORTCUT_TEXT})`}
          onClick={onTogglePause}
        >
          {pauseLabel}
        </button>
      )}
      {live ? (
        <span className="timer" role="timer" data-paused={phase === "paused"}>
          {elapsed}
        </span>
      ) : status ? (
        <Status status={status} onRevealFile={onRevealFile} />
      ) : (
        <span className="caption">or press {SHORTCUT_TEXT}</span>
      )}
      <span className="spacer" />
      {fileDetails}
      <div className="where">
        <div className="caption">Saved to</div>
        <div>{folderLabel}</div>
      </div>
      <button type="button" className="button" onClick={onOpenFolder}>
        Open folder
      </button>
      <button
        type="button"
        className="icon-button"
        aria-label="Settings"
        aria-expanded={settingsOpen}
        title="Settings"
        onClick={onToggleSettings}
      >
        <SettingsIcon />
      </button>
    </footer>
  );
}

function Status({ status, onRevealFile }: { status: RecorderStatus; onRevealFile: (path: string) => void }) {
  if (status.kind === "error") {
    return (
      <span className="status error caption" role="alert" title={status.detail}>
        {status.message}
      </span>
    );
  }

  const label = status.kind === "saved" ? "Saved" : status.count > 1 ? `Recovered ${status.count} recordings` : "Recovered";
  return (
    <span className="status caption" role="status">
      <span className="status-icon" aria-hidden="true">
        <CheckIcon />
      </span>
      <span>{label}:</span>
      <button type="button" className="file-link" title="Show in folder" onClick={() => onRevealFile(status.path)}>
        {fileName(status.path)}
      </button>
    </span>
  );
}
