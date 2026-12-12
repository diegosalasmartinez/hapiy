import { useCallback, useRef, useState } from "react";
import type { MonitorInfo } from "../lib/api";
import { formatResolution } from "../lib/format";
import { ChevronDownIcon } from "./Icons";
import { Menu, MenuItem } from "./Menu";

interface MonitorPickerProps {
  monitors: MonitorInfo[];
  selected: MonitorInfo | undefined;
  disabled: boolean;
  onSelect: (id: number) => void;
}

export function MonitorPicker({ monitors, selected, disabled, onSelect }: MonitorPickerProps) {
  const buttonRef = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const close = useCallback(() => setOpen(false), []);

  return (
    <>
      <button
        ref={buttonRef}
        type="button"
        className="combo"
        aria-haspopup="listbox"
        aria-expanded={open}
        disabled={disabled || monitors.length === 0}
        onClick={() => setOpen((value) => !value)}
      >
        <span>{selected?.name ?? "No monitor found"}</span>
        {selected && <span className="caption">{formatResolution(selected.width, selected.height)}</span>}
        <ChevronDownIcon />
      </button>
      {open && buttonRef.current && (
        <Menu anchor={buttonRef.current} align="end" role="listbox" label="Monitor" onClose={close}>
          {monitors.map((monitor) => (
            <MenuItem
              key={monitor.id}
              role="option"
              checked={monitor.id === selected?.id}
              caption={formatResolution(monitor.width, monitor.height)}
              onSelect={() => {
                onSelect(monitor.id);
                close();
              }}
            >
              {monitor.name}
            </MenuItem>
          ))}
        </Menu>
      )}
    </>
  );
}
