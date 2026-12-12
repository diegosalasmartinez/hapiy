import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "./App";
import "./styles/tokens.css";
import "./styles/app.css";

if (import.meta.env.PROD) {
  // A desktop app has no browser context menu and must not reload itself.
  document.addEventListener("contextmenu", (event) => event.preventDefault());
  document.addEventListener("keydown", (event) => {
    const reload = event.key === "F5" || (event.ctrlKey && !event.shiftKey && event.key.toLowerCase() === "r");
    if (reload) event.preventDefault();
  });
}

createRoot(document.getElementById("root") as HTMLElement).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
