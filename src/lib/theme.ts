import { useEffect } from "react";
import type { ThemeChoice } from "./settings";

export type Theme = Exclude<ThemeChoice, "system">;

const lightQuery = matchMedia("(prefers-color-scheme: light)");

export function resolveTheme(choice: ThemeChoice): Theme {
  if (choice !== "system") return choice;
  return lightQuery.matches ? "light" : "slate";
}

export function useTheme(choice: ThemeChoice) {
  useEffect(() => {
    const apply = () => {
      document.documentElement.dataset.theme = resolveTheme(choice);
    };
    apply();
    lightQuery.addEventListener("change", apply);
    return () => lightQuery.removeEventListener("change", apply);
  }, [choice]);
}
