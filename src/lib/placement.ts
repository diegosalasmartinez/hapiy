const GAP = 4;
const EDGE = 8;

/** Places an overlay below its anchor, or above it when the window has no room below. */
export function placeOverlay(anchor: HTMLElement, overlay: HTMLElement, align: "start" | "end") {
  const target = anchor.getBoundingClientRect();
  const { width, height } = overlay.getBoundingClientRect();
  const fitsBelow = target.bottom + GAP + height <= window.innerHeight - EDGE;
  const top = fitsBelow ? target.bottom + GAP : Math.max(EDGE, target.top - GAP - height);
  const preferred = align === "end" ? target.right - width : target.left;
  const left = Math.min(Math.max(EDGE, preferred), window.innerWidth - width - EDGE);
  return { top, left };
}
