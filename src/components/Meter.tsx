import { useEffect, useRef } from "react";
import { CLIP_PEAK, meterPercent, subscribeLevel } from "../lib/levels";

/**
 * Updates the bar directly, so twenty readings a second do not re-render the audio panel.
 * `gain` previews a boost the recording will apply, without restarting the measurement.
 */
export function Meter({ source, gain = 1 }: { source: string; gain?: number }) {
  const barRef = useRef<HTMLElement>(null);
  const gainRef = useRef(gain);
  gainRef.current = gain;

  useEffect(
    () =>
      subscribeLevel(source, (measured) => {
        const peak = Math.min(1, measured * gainRef.current);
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
