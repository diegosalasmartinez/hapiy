import { useCallback, useRef, useState } from "react";
import type { AudioApp } from "../lib/api";
import { type Track, type TrackKind, trackNumbers } from "../lib/tracks";
import { Switch } from "./Controls";
import { Meter } from "./Meter";
import {
  AppWindowIcon,
  ChevronDownIcon,
  CloseIcon,
  MicrophoneIcon,
  PlusIcon,
  SpeakerIcon,
} from "./Icons";
import { Menu, MenuItem, MenuNote } from "./Menu";

const ICONS: Record<TrackKind, typeof SpeakerIcon> = {
  system: SpeakerIcon,
  microphone: MicrophoneIcon,
  app: AppWindowIcon,
};

/** Matches the backend limit: past +12 dB, room noise rises as much as the voice. */
const MAX_BOOST_DB = 12;

interface AudioPanelProps {
  tracks: Track[];
  locked: boolean;
  onToggle: (key: string, enabled: boolean) => void;
  onSelectDevice: (key: string, deviceId: string) => void;
  onBoost: (boostDb: number) => void;
  onRemove: (key: string) => void;
  onAddApp: (app: AudioApp) => void;
  loadApps: () => Promise<AudioApp[]>;
}

export function AudioPanel({
  tracks,
  locked,
  onToggle,
  onSelectDevice,
  onBoost,
  onRemove,
  onAddApp,
  loadApps,
}: AudioPanelProps) {
  const numbers = trackNumbers(tracks);

  return (
    <div className="side-body">
      <div className="row-head">
        <span className="strong" id="audio-title">
          Audio
        </span>
        <span className="caption">Each source on its own track</span>
      </div>
      <div className="tracks" role="list" aria-labelledby="audio-title">
        {tracks.map((track) => (
          <TrackRow
            key={track.key}
            track={track}
            number={numbers.get(track.key)}
            locked={locked}
            onToggle={onToggle}
            onSelectDevice={onSelectDevice}
            onBoost={onBoost}
            onRemove={onRemove}
          />
        ))}
      </div>
      <AddAppButton
        disabled={locked}
        exclude={new Set(tracks.map((track) => track.executable).filter(Boolean))}
        loadApps={loadApps}
        onAddApp={onAddApp}
      />
    </div>
  );
}

interface TrackRowProps {
  track: Track;
  number: number | undefined;
  locked: boolean;
  onToggle: (key: string, enabled: boolean) => void;
  onSelectDevice: (key: string, deviceId: string) => void;
  onBoost: (boostDb: number) => void;
  onRemove: (key: string) => void;
}

function TrackRow({ track, number, locked, onToggle, onSelectDevice, onBoost, onRemove }: TrackRowProps) {
  const Icon = ICONS[track.kind];
  const deviceRef = useRef<HTMLButtonElement>(null);
  const [menuOpen, setMenuOpen] = useState(false);
  const closeMenu = useCallback(() => setMenuOpen(false), []);
  const lockedHint = locked ? "Sources can't change while recording" : undefined;

  return (
    <div className="track" role="listitem" data-enabled={track.enabled}>
      <span className="track-icon" aria-hidden="true">
        <Icon />
      </span>
      <div className="track-text">
        <div className="track-name">
          <span>{track.name}</span>
          {number !== undefined && <b>A{number}</b>}
        </div>
        {track.kind === "app" ? (
          <span className="device">
            <span>Only this app's audio</span>
          </span>
        ) : (
          <button
            ref={deviceRef}
            type="button"
            className="device"
            aria-haspopup="listbox"
            aria-expanded={menuOpen}
            aria-label={`Device for ${track.name}: ${track.device?.name ?? "none"}`}
            disabled={locked || !track.devices?.length}
            title={lockedHint}
            onClick={() => setMenuOpen((value) => !value)}
          >
            <span>{track.device?.name ?? "No device found"}</span>
            <ChevronDownIcon size={8} />
          </button>
        )}
      </div>
      <div className="track-actions">
        {track.kind === "app" && !locked && (
          <button
            type="button"
            className="icon-button compact"
            aria-label={`Remove ${track.name}`}
            title="Remove"
            onClick={() => onRemove(track.key)}
          >
            <CloseIcon />
          </button>
        )}
        <span title={lockedHint}>
          <Switch
            checked={track.enabled}
            disabled={locked || (track.kind !== "app" && !track.device)}
            label={`Record ${track.name}`}
            onChange={(enabled) => onToggle(track.key, enabled)}
          />
        </span>
      </div>
      <Meter source={track.key} gain={10 ** ((track.boostDb ?? 0) / 20)} />
      {track.kind === "microphone" && track.enabled && (
        <label className="boost caption" title={lockedHint}>
          <span>Boost</span>
          <input
            type="range"
            min={0}
            max={MAX_BOOST_DB}
            step={1}
            value={track.boostDb ?? 0}
            disabled={locked}
            aria-valuetext={`plus ${track.boostDb ?? 0} decibels`}
            onChange={(event) => onBoost(Number(event.currentTarget.value))}
          />
          <span className="boost-value">{track.boostDb ? `+${track.boostDb}` : 0} dB</span>
        </label>
      )}
      {menuOpen && deviceRef.current && (
        <Menu anchor={deviceRef.current} role="listbox" label={`${track.name} device`} onClose={closeMenu}>
          {track.devices?.map((device) => (
            <MenuItem
              key={device.id}
              role="option"
              checked={device.id === track.device?.id}
              caption={device.isDefault ? "Default" : undefined}
              onSelect={() => {
                onSelectDevice(track.key, device.id);
                closeMenu();
              }}
            >
              {device.name}
            </MenuItem>
          ))}
        </Menu>
      )}
    </div>
  );
}

interface AddAppButtonProps {
  disabled: boolean;
  exclude: Set<string | undefined>;
  loadApps: () => Promise<AudioApp[]>;
  onAddApp: (app: AudioApp) => void;
}

function AddAppButton({ disabled, exclude, loadApps, onAddApp }: AddAppButtonProps) {
  const buttonRef = useRef<HTMLButtonElement>(null);
  const [apps, setApps] = useState<AudioApp[] | null>(null);
  const [open, setOpen] = useState(false);
  const close = useCallback(() => setOpen(false), []);

  const toggle = async () => {
    if (open) return close();
    setApps(null);
    setOpen(true);
    try {
      setApps(await loadApps());
    } catch {
      setApps([]);
    }
  };

  const available = apps?.filter((app) => !exclude.has(app.executable));

  return (
    <>
      <button
        ref={buttonRef}
        type="button"
        className="text-button"
        aria-haspopup="menu"
        aria-expanded={open}
        disabled={disabled}
        onClick={toggle}
      >
        <PlusIcon />
        Add audio from an app
      </button>
      {open && buttonRef.current && (
        <Menu anchor={buttonRef.current} label="Apps with audio" onClose={close}>
          <MenuNote>Records only that app's sound, without notifications or music from other apps.</MenuNote>
          {available === undefined && <MenuNote>Looking for apps…</MenuNote>}
          {available?.length === 0 && <MenuNote>No other apps are playing audio</MenuNote>}
          {available?.map((app) => (
            <MenuItem
              key={app.executable}
              caption={app.executable.split("\\").pop()}
              onSelect={() => {
                onAddApp(app);
                close();
              }}
            >
              {app.name}
            </MenuItem>
          ))}
        </Menu>
      )}
    </>
  );
}
