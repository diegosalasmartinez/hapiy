import { type ReactNode, useId, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import type { MonitorInfo } from "../lib/api";
import { placeOverlay } from "../lib/placement";
import type { Settings } from "../lib/settings";
import { type Track, hasMixedTrack, trackNumbers } from "../lib/tracks";
import { InfoIcon } from "./Icons";

interface FileDetailsProps {
  monitor: MonitorInfo | undefined;
  tracks: Track[];
  settings: Settings;
}

/** What the recording will contain. Most people only record and share, so it stays out of sight until asked for. */
export function FileDetails({ monitor, tracks, settings }: FileDetailsProps) {
  const buttonRef = useRef<HTMLButtonElement>(null);
  const [hovered, setHovered] = useState(false);
  const [focused, setFocused] = useState(false);
  const [dismissed, setDismissed] = useState(false);
  const id = useId();
  const open = (hovered || focused) && !dismissed;

  const mixed = hasMixedTrack(tracks);
  const numbers = trackNumbers(tracks);
  const items = [
    { number: "V", label: "Video" },
    ...(mixed ? [{ number: "A1", label: "All audio" }] : []),
    ...tracks
      .filter((track) => track.enabled)
      .map((track) => ({ number: `A${numbers.get(track.key)}`, label: track.name })),
  ];

  return (
    <>
      <button
        ref={buttonRef}
        type="button"
        className="icon-button compact"
        aria-label="File details"
        aria-describedby={open ? id : undefined}
        onPointerEnter={() => setHovered(true)}
        onPointerLeave={() => {
          setHovered(false);
          setDismissed(false);
        }}
        onFocus={() => setFocused(true)}
        onBlur={() => {
          setFocused(false);
          setDismissed(false);
        }}
        onKeyDown={(event) => {
          if (event.key === "Escape") setDismissed(true);
        }}
      >
        <InfoIcon />
      </button>
      {open && buttonRef.current && (
        <Details id={id} anchor={buttonRef.current}>
          {monitor && (
            <div className="mono">
              MP4 · {monitor.width}×{monitor.height} · {settings.frameRate} fps
            </div>
          )}
          <ul className="tags">
            {items.map((item) => (
              <li key={item.number} className="tag">
                <b>{item.number}</b>
                {item.label}
              </li>
            ))}
          </ul>
          {mixed && (
            <p className="caption">
              Players play A1. Video editors also show each source on its own track, to adjust or cut it separately.
            </p>
          )}
        </Details>
      )}
    </>
  );
}

function Details({ id, anchor, children }: { id: string; anchor: HTMLElement; children: ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  const [position, setPosition] = useState<{ top: number; left: number } | null>(null);

  useLayoutEffect(() => {
    if (ref.current) setPosition(placeOverlay(anchor, ref.current, "end"));
  }, [anchor]);

  return createPortal(
    <div ref={ref} id={id} role="tooltip" className="details" style={position ?? { visibility: "hidden" }}>
      {children}
    </div>,
    document.body,
  );
}
