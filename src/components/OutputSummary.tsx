import type { MonitorInfo } from "../lib/api";
import type { Settings } from "../lib/settings";
import type { Track } from "../lib/tracks";

interface OutputSummaryProps {
  monitor: MonitorInfo | undefined;
  tracks: Track[];
  settings: Settings;
}

export function OutputSummary({ monitor, tracks, settings }: OutputSummaryProps) {
  const enabled = tracks.filter((track) => track.enabled);
  const items = [
    { number: "V", label: "Video" },
    ...enabled.map((track, index) => ({ number: `A${index + 1}`, label: track.name })),
  ];
  if (settings.mixedTrack && enabled.length > 1) {
    items.push({ number: `A${enabled.length + 1}`, label: "All audio mixed" });
  }

  return (
    <div className="output">
      <span className="caption">In the file</span>
      <div className="tags">
        {items.map((item) => (
          <span key={item.number} className="tag">
            <b>{item.number}</b>
            {item.label}
          </span>
        ))}
      </div>
      {monitor && (
        <span className="caption mono">
          {settings.container.toUpperCase()} · {monitor.width}×{monitor.height} · {settings.frameRate} fps
        </span>
      )}
    </div>
  );
}
