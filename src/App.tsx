import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { useCallback, useEffect, useMemo, useState } from "react";
import { AudioPanel } from "./components/AudioPanel";
import { CommandBar } from "./components/CommandBar";
import { MonitorPicker } from "./components/MonitorPicker";
import { FileDetails } from "./components/FileDetails";
import { Preview } from "./components/Preview";
import { SettingsPanel } from "./components/SettingsPanel";
import {
  type AudioApp,
  type AudioDevices,
  type MonitorInfo,
  type RecordingRequest,
  defaultOutputFolder,
  listAudioApps,
  listAudioDevices,
  listMonitors,
  openFolder,
  recoverRecordings,
  watchLevels,
} from "./lib/api";
import { displayFolder, formatDuration } from "./lib/format";
import { useRecorder } from "./lib/recorder";
import { useSettings } from "./lib/settings";
import { useFont } from "./lib/fonts";
import { useTheme } from "./lib/theme";
import { type Track, resolveDevice } from "./lib/tracks";

interface AppTrack {
  app: AudioApp;
  enabled: boolean;
}

export default function App() {
  const [settings, updateSettings] = useSettings();
  useTheme(settings.theme);
  useFont(settings.font);

  const [monitors, setMonitors] = useState<MonitorInfo[]>([]);
  const [monitorId, setMonitorId] = useState<number>();
  const [devices, setDevices] = useState<AudioDevices>({ outputs: [], inputs: [] });
  const [appTracks, setAppTracks] = useState<AppTrack[]>([]);
  const [defaultFolder, setDefaultFolder] = useState<string | null>(null);
  const [settingsOpen, setSettingsOpen] = useState(false);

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
        source: { kind: "system", deviceId: settings.systemAudio.deviceId },
        devices: devices.outputs,
        device: output,
      },
      {
        key: "microphone",
        kind: "microphone",
        name: "Microphone",
        enabled: settings.microphone.enabled && Boolean(input),
        source: { kind: "microphone", deviceId: settings.microphone.deviceId },
        devices: devices.inputs,
        device: input,
        boostDb: settings.microphone.boostDb,
      },
      ...appTracks.map(({ app, enabled }) => ({
        key: app.executable,
        kind: "app" as const,
        name: app.name,
        enabled,
        source: { kind: "app" as const, pid: app.pid },
        executable: app.executable,
      })),
    ];
  }, [devices, settings.systemAudio, settings.microphone, appTracks]);

  const folder = settings.folder ?? defaultFolder;

  const watched = JSON.stringify(
    tracks.filter((track) => track.enabled).map((track) => ({ key: track.key, source: track.source })),
  );
  useEffect(() => {
    watchLevels(JSON.parse(watched));
  }, [watched]);

  const buildRequest = (): RecordingRequest | null => {
    if (!monitor || !folder) return null;
    const sources = tracks
      .filter((track) => track.enabled)
      .map((track) => (track.boostDb ? { ...track.source, boostDb: track.boostDb } : track.source));
    return { monitorId: monitor.id, frameRate: settings.frameRate, folder, sources };
  };

  const recorder = useRecorder(buildRequest);
  const recording = recorder.phase !== "idle";
  const elapsed = formatDuration(recorder.elapsed);

  const { setStatus } = recorder;
  useEffect(() => {
    if (!folder) return;
    recoverRecordings(folder).then((recovered) => {
      if (recovered.length > 0) {
        setStatus({ kind: "recovered", path: recovered[recovered.length - 1], count: recovered.length });
      }
    });
  }, [folder, setStatus]);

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
          <Preview monitorId={monitor?.id} aspect={monitor ? monitor.width / monitor.height : 16 / 9} state={recorder.phase === "recording" || recorder.phase === "paused" ? recorder.phase : "idle"} elapsed={elapsed} />
        </section>

        <aside className="side" aria-label="Audio sources">
          <AudioPanel
            tracks={tracks}
            locked={recording}
            onToggle={toggleTrack}
            onSelectDevice={selectDevice}
            onBoost={(boostDb) => updateSettings({ microphone: { ...settings.microphone, boostDb } })}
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
        phase={recorder.phase}
        canRecord={Boolean(monitor && folder)}
        elapsed={elapsed}
        status={recorder.status}
        folderLabel={folderLabel}
        fileDetails={<FileDetails monitor={monitor} tracks={tracks} settings={settings} />}
        settingsOpen={settingsOpen}
        onToggleRecording={recorder.toggle}
        onTogglePause={recorder.togglePause}
        onRevealFile={(path) => revealItemInDir(path)}
        onOpenFolder={() => folder && openFolder(folder)}
        onToggleSettings={() => setSettingsOpen((value) => !value)}
      />
    </div>
  );
}
