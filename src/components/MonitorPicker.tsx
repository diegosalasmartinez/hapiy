import type { MonitorInfo } from "../lib/api";
import { formatResolution } from "../lib/format";
import { Select } from "./Controls";

interface MonitorPickerProps {
  monitors: MonitorInfo[];
  selected: MonitorInfo | undefined;
  disabled: boolean;
  onSelect: (id: number) => void;
}

export function MonitorPicker({ monitors, selected, disabled, onSelect }: MonitorPickerProps) {
  return (
    <Select
      label="Monitor"
      value={selected?.id}
      placeholder="No monitor found"
      disabled={disabled}
      options={monitors.map((monitor) => ({
        value: monitor.id,
        label: monitor.name,
        caption: formatResolution(monitor.width, monitor.height),
      }))}
      onChange={onSelect}
    />
  );
}
