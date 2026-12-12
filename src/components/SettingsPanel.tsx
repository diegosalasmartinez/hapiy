import { useEffect, useRef } from "react";
import type { Container, FrameRate, Settings, ThemeChoice } from "../lib/settings";
import { Keys, Segmented, Switch } from "./Controls";
import { BackIcon } from "./Icons";
import { RECORD_SHORTCUT } from "./CommandBar";

const THEMES: { id: ThemeChoice; name: string; detail?: string; swatch: [string, string] }[] = [
  { id: "slate", name: "Slate", swatch: ["#182033", "#7AA2FF"] },
  { id: "light", name: "Light", swatch: ["#F7F8FB", "#2457D6"] },
  { id: "graphite", name: "Graphite", swatch: ["#202020", "#7AA2FF"] },
  { id: "system", name: "System", detail: "Match Windows", swatch: ["#182033", "#F7F8FB"] },
];

interface SettingsPanelProps {
  open: boolean;
  settings: Settings;
  folderLabel: string;
  locked: boolean;
  onChange: (patch: Partial<Settings>) => void;
  onChooseFolder: () => void;
  onClose: () => void;
}

export function SettingsPanel({ open, settings, folderLabel, locked, onChange, onChooseFolder, onClose }: SettingsPanelProps) {
  const backRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (open) backRef.current?.focus();
  }, [open]);

  return (
    <section className="settings" data-open={open} aria-labelledby="settings-title" aria-hidden={!open} inert={!open}>
      <div className="settings-head">
        <button ref={backRef} type="button" className="icon-button" aria-label="Back" onClick={onClose}>
          <BackIcon />
        </button>
        <h2 id="settings-title">Settings</h2>
      </div>
      <div className="settings-body">
        <div className="group">
          <span className="strong" id="theme-title">
            Theme
          </span>
          <div role="radiogroup" aria-labelledby="theme-title">
            {THEMES.map((theme) => (
              <button
                key={theme.id}
                type="button"
                role="radio"
                className="option"
                aria-checked={settings.theme === theme.id}
                onClick={() => onChange({ theme: theme.id })}
              >
                <span className="swatch" aria-hidden="true">
                  <i style={{ background: theme.swatch[0] }} />
                  <i style={{ background: theme.swatch[1] }} />
                </span>
                <span className="option-label">
                  {theme.name}
                  {theme.detail && <span className="caption">{theme.detail}</span>}
                </span>
                <span className="radio" aria-hidden="true" />
              </button>
            ))}
          </div>
        </div>

        <div className="group">
          <span className="strong">Recording</span>
          <div className="setting">
            <div>
              Folder
              <span className="caption sub">{folderLabel}</span>
            </div>
            <button type="button" className="button" disabled={locked} onClick={onChooseFolder}>
              Change
            </button>
          </div>
          <div className="setting">
            <span>Frame rate</span>
            <Segmented<FrameRate>
              label="Frame rate"
              value={settings.frameRate}
              disabled={locked}
              options={[
                { value: 30, label: "30" },
                { value: 60, label: "60" },
              ]}
              onChange={(frameRate) => onChange({ frameRate })}
            />
          </div>
          <div className="setting">
            <span>Format</span>
            <Segmented<Container>
              label="Format"
              value={settings.container}
              disabled={locked}
              options={[
                { value: "mp4", label: "MP4" },
                { value: "mkv", label: "MKV" },
              ]}
              onChange={(container) => onChange({ container })}
            />
          </div>
          <div className="setting">
            <div>
              Extra track with all audio mixed
              <span className="caption sub">For players that only play the first audio track</span>
            </div>
            <Switch
              checked={settings.mixedTrack}
              disabled={locked}
              label="Extra track with all audio mixed"
              onChange={(mixedTrack) => onChange({ mixedTrack })}
            />
          </div>
          <div className="setting">
            <span>Start or stop recording</span>
            <Keys keys={RECORD_SHORTCUT} />
          </div>
        </div>
      </div>
    </section>
  );
}
