import { useEffect, useRef } from "react";
import { CLIP_PEAK, meterPercent, subscribeLevel } from "../lib/levels";

/** Updates the bar directly, so twenty readings a second do not re-render the audio panel. */
export function Meter({ source }: { source: string }) {
  const barRef = useRef<HTMLElement>(null);

  useEffect(
    () =>
      subscribeLevel(source, (peak) => {
        const bar = barRef.current;
        if (!bar) return;
        bar.style.width = `${meterPercent(peak)}%`;
        bar.classList.toggle("hot", peak >= CLIP_PEAK);
      }),
    [source],
  );

  return (
    <div className="meter" aria-hidden="true">
      <i ref={barRef} />
    </div>
  );
}
