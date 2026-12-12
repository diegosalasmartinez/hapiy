import { Keys } from "./Controls";
import { SettingsIcon } from "./Icons";

export const RECORD_SHORTCUT = ["Ctrl", "Shift", "R"];

interface CommandBarProps {
  recording: boolean;
  canRecord: boolean;
  recordHint?: string;
  elapsed: string;
  folderLabel: string;
  settingsOpen: boolean;
  onToggleRecording: () => void;
  onOpenFolder: () => void;
  onToggleSettings: () => void;
}

export function CommandBar({
  recording,
  canRecord,
  recordHint,
  elapsed,
  folderLabel,
  settingsOpen,
  onToggleRecording,
  onOpenFolder,
  onToggleSettings,
}: CommandBarProps) {
  return (
    <footer className="command-bar">
      <button
        type="button"
        className="button accent record"
        data-recording={recording}
        disabled={!canRecord}
        title={recordHint}
        onClick={onToggleRecording}
      >
        <span className="record-dot" aria-hidden="true" />
        {recording ? "Stop" : "Record"}
      </button>
      {recording ? (
        <span className="timer" role="timer">
          {elapsed}
        </span>
      ) : (
        <Keys keys={RECORD_SHORTCUT} label="Shortcut: Control Shift R" />
      )}
      <span className="spacer" />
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
