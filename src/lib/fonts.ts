import { useEffect } from "react";
import atkinson from "@fontsource-variable/atkinson-hyperlegible-next/files/atkinson-hyperlegible-next-latin-wght-normal.woff2?url";
import plex from "@fontsource-variable/ibm-plex-sans/files/ibm-plex-sans-latin-wght-normal.woff2?url";
import inter from "@fontsource-variable/inter/files/inter-latin-wght-normal.woff2?url";

export type FontChoice = "segoe" | "inter" | "plex" | "atkinson";

/** Latin only: the interface is in English, and device or app names in other scripts fall back to Segoe UI. */
const BUNDLED: Record<string, string> = {
  "Inter Variable": inter,
  "IBM Plex Sans Variable": plex,
  "Atkinson Hyperlegible Next Variable": atkinson,
};

for (const [family, url] of Object.entries(BUNDLED)) {
  document.fonts.add(new FontFace(family, `url(${url})`, { weight: "100 900", display: "swap" }));
}

export const FONTS: { value: FontChoice; label: string; caption?: string; family: string }[] = [
  { value: "segoe", label: "Segoe UI", caption: "Windows", family: '"Segoe UI Variable Text", "Segoe UI"' },
  { value: "inter", label: "Inter", family: '"Inter Variable"' },
  { value: "plex", label: "IBM Plex Sans", family: '"IBM Plex Sans Variable"' },
  { value: "atkinson", label: "Atkinson Hyperlegible", caption: "Easier to read", family: '"Atkinson Hyperlegible Next Variable"' },
];

export const fontStack = (family: string) => `${family}, "Segoe UI", system-ui, sans-serif`;

export function useFont(choice: FontChoice) {
  useEffect(() => {
    const font = FONTS.find((option) => option.value === choice) ?? FONTS[0];
    document.documentElement.style.setProperty("--font-ui", fontStack(font.family));
  }, [choice]);
}
