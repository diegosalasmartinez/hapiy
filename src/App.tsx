import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { useCallback, useEffect, useMemo, useState } from "react";
import { AudioPanel } from "./components/AudioPanel";
import { CommandBar } from "./components/CommandBar";
import { MonitorPicker } from "./components/MonitorPicker";
import { OutputSummary } from "./components/OutputSummary";
import { Preview } from "./components/Preview";
import { SettingsPanel } from "./components/SettingsPanel";
import {
  type AudioApp,
  type AudioDevices,
  type MonitorInfo,
  defaultOutputFolder,
  listAudioApps,
  listAudioDevices,
  listMonitors,
  openFolder,
} from "./lib/api";
import { displayFolder, formatDuration } from "./lib/format";
import { useSettings } from "./lib/settings";
import { useTheme } from "./lib/theme";
import { type Track, resolveDevice } from "./lib/tracks";

interface AppTrack {
  app: AudioApp;
  enabled: boolean;
}

export default function App() {
  const [settings, updateSettings] = useSettings();
  useTheme(settings.theme);

  const [monitors, setMonitors] = useState<MonitorInfo[]>([]);
  const [monitorId, setMonitorId] = useState<number>();
  const [devices, setDevices] = useState<AudioDevices>({ outputs: [], inputs: [] });
  const [appTracks, setAppTracks] = useState<AppTrack[]>([]);
  const [defaultFolder, setDefaultFolder] = useState<string | null>(null);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const recording = false;

  const refreshSources = useCallback(async () => {
    const [nextMonitors, nextDevices] = await Promise.all([listMonitors(), listAudioDevices()]);
    setMonitors(nextMonitors);
    setDevices(nextDevices);
  }, []);

  useEffect(() => {
    refreshSources();
    defaultOutputFolder().then(setDefaultFolder);
    // Devices plugged in while the app was in the background show up on return.
    window.addEventListener("focus", refreshSources);
    return () => window.removeEventListener("focus", refreshSources);
  }, [refreshSources]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") setSettingsOpen(false);
    };
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, []);

  const monitor = monitors.find((candidate) => candidate.id === monitorId) ?? monitors[0];

  const tracks = useMemo<Track[]>(() => {
    const output = resolveDevice(devices.outputs, settings.systemAudio.deviceId);
    const input = resolveDevice(devices.inputs, settings.microphone.deviceId);
    return [
      {
        key: "system",
        kind: "system",
        name: "System sound",
        enabled: settings.systemAudio.enabled && Boolean(output),
        devices: devices.outputs,
        device: output,
      },
      {
        key: "microphone",
        kind: "microphone",
        name: "Microphone",
        enabled: settings.microphone.enabled && Boolean(input),
        devices: devices.inputs,
        device: input,
      },
      ...appTracks.map(({ app, enabled }) => ({
        key: app.executable,
        kind: "app" as const,
        name: app.name,
        enabled,
        executable: app.executable,
      })),
    ];
  }, [devices, settings.systemAudio, settings.microphone, appTracks]);

  const toggleTrack = (key: string, enabled: boolean) => {
    if (key === "system") return updateSettings({ systemAudio: { ...settings.systemAudio, enabled } });
    if (key === "microphone") return updateSettings({ microphone: { ...settings.microphone, enabled } });
    setAppTracks((current) => current.map((track) => (track.app.executable === key ? { ...track, enabled } : track)));
  };

  // Choosing the Windows default stores no id, so the track keeps following the default device.
  const selectDevice = (key: string, deviceId: string) => {
    const list = key === "system" ? devices.outputs : devices.inputs;
    const stored = list.find((device) => device.id === deviceId)?.isDefault ? null : deviceId;
    if (key === "system") updateSettings({ systemAudio: { ...settings.systemAudio, deviceId: stored } });
    else updateSettings({ microphone: { ...settings.microphone, deviceId: stored } });
  };

  const folder = settings.folder ?? defaultFolder;
  const videosFolder = defaultFolder?.slice(0, defaultFolder.lastIndexOf("\\")) ?? null;
  const folderLabel = folder ? displayFolder(folder, videosFolder) : "";

  const chooseFolder = async () => {
    const chosen = await openDialog({ directory: true, defaultPath: folder ?? undefined, title: "Save recordings to" });
    if (typeof chosen === "string") updateSettings({ folder: chosen === defaultFolder ? null : chosen });
  };

  return (
    <div className="window">
      <div className="content">
        <section className="main" aria-labelledby="screen-title">
          <div className="row-head">
            <span className="strong" id="screen-title">
              Screen
            </span>
            <MonitorPicker monitors={monitors} selected={monitor} disabled={recording} onSelect={setMonitorId} />
          </div>
          <Preview monitorId={monitor?.id} recording={recording} elapsed={formatDuration(0)} />
          <OutputSummary monitor={monitor} tracks={tracks} settings={settings} />
        </section>

        <aside className="side" aria-label="Audio sources">
          <AudioPanel
            tracks={tracks}
            locked={recording}
            onToggle={toggleTrack}
            onSelectDevice={selectDevice}
            onRemove={(key) => setAppTracks((current) => current.filter((track) => track.app.executable !== key))}
            onAddApp={(app) => setAppTracks((current) => [...current, { app, enabled: true }])}
            loadApps={listAudioApps}
          />
          <SettingsPanel
            open={settingsOpen}
            settings={settings}
            folderLabel={folderLabel}
            locked={recording}
            onChange={updateSettings}
            onChooseFolder={chooseFolder}
            onClose={() => setSettingsOpen(false)}
          />
        </aside>

        {settingsOpen && <div className="scrim" onClick={() => setSettingsOpen(false)} />}
      </div>

      <CommandBar
        recording={recording}
        canRecord={false}
        recordHint="Recording isn't available yet"
        elapsed={formatDuration(0)}
        folderLabel={folderLabel}
        settingsOpen={settingsOpen}
        onToggleRecording={() => {}}
        onOpenFolder={() => folder && openFolder(folder)}
        onToggleSettings={() => setSettingsOpen((value) => !value)}
      />
    </div>
  );
}
