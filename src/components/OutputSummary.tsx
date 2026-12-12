import type { MonitorInfo } from "../lib/api";
import type { Settings } from "../lib/settings";
import { type Track, hasMixedTrack, trackNumbers } from "../lib/tracks";

interface OutputSummaryProps {
  monitor: MonitorInfo | undefined;
  tracks: Track[];
  settings: Settings;
}

export function OutputSummary({ monitor, tracks, settings }: OutputSummaryProps) {
  const numbers = trackNumbers(tracks);
  const items = [
    { number: "V", label: "Video" },
    ...(hasMixedTrack(tracks) ? [{ number: "A1", label: "All audio" }] : []),
    ...tracks
      .filter((track) => track.enabled)
      .map((track) => ({ number: `A${numbers.get(track.key)}`, label: track.name })),
  ];

  return (
    <div className="output">
      <div className="output-head">
        <span className="caption">In the file</span>
        {monitor && (
          <span className="caption mono">
            MP4 · {monitor.width}×{monitor.height} · {settings.frameRate} fps
          </span>
        )}
      </div>
      <div className="tags">
        {items.map((item) => (
          <span key={item.number} className="tag">
            <b>{item.number}</b>
            {item.label}
          </span>
        ))}
      </div>
    </div>
  );
}
