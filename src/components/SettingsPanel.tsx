import { useEffect, useRef } from "react";
import type { FrameRate, Settings, ThemeChoice } from "../lib/settings";
import { type FontChoice, FONTS, fontStack } from "../lib/fonts";
import { Keys, Segmented, Select, type SelectOption } from "./Controls";
import { BackIcon } from "./Icons";
import { PAUSE_SHORTCUT, RECORD_SHORTCUT } from "./CommandBar";

const THEMES: SelectOption<ThemeChoice>[] = [
  { value: "slate", label: "Slate" },
  { value: "light", label: "Light" },
  { value: "graphite", label: "Graphite" },
  { value: "system", label: "System", caption: "Match Windows" },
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
          <span className="strong">Appearance</span>
          <div className="setting">
            <span>Theme</span>
            <Select<ThemeChoice>
              label="Theme"
              value={settings.theme}
              options={THEMES}
              onChange={(theme) => onChange({ theme })}
            />
          </div>
          <div className="setting">
            <span>Font</span>
            <Select<FontChoice>
              label="Font"
              value={settings.font}
              options={FONTS.map((font) => ({ ...font, style: { fontFamily: fontStack(font.family) } }))}
              onChange={(font) => onChange({ font })}
            />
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
            <span>Start or stop recording</span>
            <Keys keys={RECORD_SHORTCUT} />
          </div>
          <div className="setting">
            <span>Pause or resume</span>
            <Keys keys={PAUSE_SHORTCUT} />
          </div>
        </div>
      </div>
    </section>
  );
}
