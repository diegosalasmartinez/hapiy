import { type ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";

const GAP = 4;
const EDGE = 8;

interface MenuProps {
  anchor: HTMLElement;
  align?: "start" | "end";
  role?: "menu" | "listbox";
  label: string;
  onClose: () => void;
  children: ReactNode;
}

export function Menu({ anchor, align = "start", role = "menu", label, onClose, children }: MenuProps) {
  const menuRef = useRef<HTMLDivElement>(null);
  const [position, setPosition] = useState<{ top: number; left: number } | null>(null);

  useLayoutEffect(() => {
    const menu = menuRef.current;
    if (!menu) return;
    const target = anchor.getBoundingClientRect();
    const { width, height } = menu.getBoundingClientRect();
    const fitsBelow = target.bottom + GAP + height <= window.innerHeight - EDGE;
    const top = fitsBelow ? target.bottom + GAP : Math.max(EDGE, target.top - GAP - height);
    const preferred = align === "end" ? target.right - width : target.left;
    const left = Math.min(Math.max(EDGE, preferred), window.innerWidth - width - EDGE);
    setPosition({ top, left });
  }, [anchor, align]);

  useEffect(() => {
    menuRef.current?.querySelector<HTMLElement>("[aria-checked='true'], button")?.focus();

    const onPointerDown = (event: PointerEvent) => {
      const target = event.target as Node;
      if (!menuRef.current?.contains(target) && !anchor.contains(target)) onClose();
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        onClose();
        anchor.focus();
      }
      if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        event.preventDefault();
        const items = [...(menuRef.current?.querySelectorAll<HTMLElement>("button") ?? [])];
        const current = items.indexOf(document.activeElement as HTMLElement);
        const step = event.key === "ArrowDown" ? 1 : -1;
        items[(current + step + items.length) % items.length]?.focus();
      }
    };
    document.addEventListener("pointerdown", onPointerDown);
    document.addEventListener("keydown", onKeyDown);
    window.addEventListener("blur", onClose);
    window.addEventListener("resize", onClose);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown);
      document.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("blur", onClose);
      window.removeEventListener("resize", onClose);
    };
  }, [anchor, onClose]);

  return createPortal(
    <div
      ref={menuRef}
      className="menu"
      role={role}
      aria-label={label}
      style={position ?? { visibility: "hidden" }}
    >
      {children}
    </div>,
    document.body,
  );
}

interface MenuItemProps {
  checked?: boolean;
  caption?: string;
  onSelect: () => void;
  children: ReactNode;
  role?: "menuitem" | "option";
}

export function MenuItem({ checked, caption, onSelect, children, role = "menuitem" }: MenuItemProps) {
  return (
    <button
      type="button"
      role={role}
      aria-checked={role === "option" ? Boolean(checked) : undefined}
      aria-selected={role === "option" ? Boolean(checked) : undefined}
      className="menu-item"
      onClick={onSelect}
    >
      <span className="menu-item-label">{children}</span>
      {caption && <span className="caption">{caption}</span>}
    </button>
  );
}

export function MenuNote({ children }: { children: ReactNode }) {
  return <div className="menu-note caption">{children}</div>;
}
