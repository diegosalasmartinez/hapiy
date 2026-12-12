import { useEffect } from "react";
import { applyWindowTheme } from "./api";
import type { ThemeChoice } from "./settings";

export type Theme = Exclude<ThemeChoice, "system">;

const lightQuery = matchMedia("(prefers-color-scheme: light)");

export function resolveTheme(choice: ThemeChoice): Theme {
  if (choice !== "system") return choice;
  return lightQuery.matches ? "light" : "slate";
}

function syncTitleBar(theme: Theme) {
  const tokens = getComputedStyle(document.documentElement);
  return applyWindowTheme({
    dark: theme !== "light",
    caption: tokens.getPropertyValue("--base"),
    text: tokens.getPropertyValue("--ink"),
    border: tokens.getPropertyValue("--line"),
  });
}

export function useTheme(choice: ThemeChoice) {
  useEffect(() => {
    const apply = () => {
      const theme = resolveTheme(choice);
      document.documentElement.dataset.theme = theme;
      syncTitleBar(theme);
    };
    apply();
    lightQuery.addEventListener("change", apply);
    return () => lightQuery.removeEventListener("change", apply);
  }, [choice]);
}
