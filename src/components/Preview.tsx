import { type CSSProperties, useEffect, useRef, useState } from "react";
import { monitorPreview } from "../lib/api";

const REFRESH_MS = 1000;
const MAX_WIDTH = 1280;

interface PreviewProps {
  monitorId: number | undefined;
  /** Width over height of the monitor, so the frame hugs the picture with no bands around it. */
  aspect: number;
  state: "idle" | "recording" | "paused";
  elapsed: string;
}

export function Preview({ monitorId, aspect, state, elapsed }: PreviewProps) {
  const frameRef = useRef<HTMLDivElement>(null);
  const [image, setImage] = useState<string | null>(null);

  useEffect(() => {
    setImage(null);
    if (monitorId === undefined) return;

    let cancelled = false;
    let timer: number | undefined;
    const refresh = async () => {
      if (!document.hidden) {
        const width = Math.round((frameRef.current?.clientWidth ?? 640) * devicePixelRatio);
        try {
          const next = await monitorPreview(monitorId, Math.min(width, MAX_WIDTH));
          if (!cancelled) setImage(next);
        } catch {
          // A failed frame keeps the previous one on screen; the next refresh retries.
        }
      }
      if (!cancelled) timer = window.setTimeout(refresh, REFRESH_MS);
    };
    refresh();
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [monitorId]);

  return (
    <div className="preview-area">
      <div
        ref={frameRef}
        className="preview"
        data-state={state}
        style={{ "--aspect": aspect } as CSSProperties}
      >
        {image && <img src={image} alt="" draggable={false} />}
        {state !== "idle" && (
          <span className="rec-chip" data-state={state}>
            {state === "paused" ? "Paused" : <i />}
            <span className="mono">{elapsed}</span>
          </span>
        )}
      </div>
    </div>
  );
}
