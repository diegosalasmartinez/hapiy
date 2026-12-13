import { type CSSProperties, type ReactNode, useCallback, useRef, useState } from "react";
import { ChevronDownIcon } from "./Icons";
import { Menu, MenuItem } from "./Menu";

interface SwitchProps {
  checked: boolean;
  disabled?: boolean;
  label: string;
  onChange: (checked: boolean) => void;
}

export function Switch({ checked, disabled, label, onChange }: SwitchProps) {
  return (
    <label className="switch">
      <input
        type="checkbox"
        role="switch"
        checked={checked}
        disabled={disabled}
        aria-label={label}
        onChange={(event) => onChange(event.currentTarget.checked)}
      />
      <span />
    </label>
  );
}

interface SegmentedProps<T extends string | number> {
  value: T;
  options: { value: T; label: string }[];
  label: string;
  disabled?: boolean;
  onChange: (value: T) => void;
}

export function Segmented<T extends string | number>({
  value,
  options,
  label,
  disabled,
  onChange,
}: SegmentedProps<T>) {
  return (
    <div className="segmented" role="group" aria-label={label}>
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          aria-pressed={option.value === value}
          disabled={disabled}
          onClick={() => onChange(option.value)}
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}

export function Keys({ keys, label }: { keys: string[]; label?: string }) {
  return (
    <span className="keys" aria-label={label}>
      {keys.map((key) => (
        <kbd key={key}>{key}</kbd>
      ))}
    </span>
  );
}

export function Row({ children }: { children: ReactNode }) {
  return <div className="row-head">{children}</div>;
}

export interface SelectOption<T> {
  value: T;
  label: string;
  caption?: string;
  style?: CSSProperties;
}

interface SelectProps<T extends string | number> {
  value: T | undefined;
  options: SelectOption<T>[];
  label: string;
  placeholder?: string;
  disabled?: boolean;
  onChange: (value: T) => void;
}

export function Select<T extends string | number>({
  value,
  options,
  label,
  placeholder,
  disabled,
  onChange,
}: SelectProps<T>) {
  const buttonRef = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const close = useCallback(() => setOpen(false), []);
  const selected = options.find((option) => option.value === value);

  return (
    <>
      <button
        ref={buttonRef}
        type="button"
        className="combo"
        aria-haspopup="listbox"
        aria-expanded={open}
        disabled={disabled || options.length === 0}
        onClick={() => setOpen((current) => !current)}
      >
        <span style={selected?.style}>{selected?.label ?? placeholder}</span>
        {selected?.caption && <span className="caption">{selected.caption}</span>}
        <ChevronDownIcon />
      </button>
      {open && buttonRef.current && (
        <Menu anchor={buttonRef.current} align="end" role="listbox" label={label} onClose={close}>
          {options.map((option) => (
            <MenuItem
              key={option.value}
              role="option"
              checked={option.value === value}
              caption={option.caption}
              onSelect={() => {
                onChange(option.value);
                close();
              }}
            >
              <span style={option.style}>{option.label}</span>
            </MenuItem>
          ))}
        </Menu>
      )}
    </>
  );
}
