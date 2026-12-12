import type { SVGProps } from "react";

type IconProps = SVGProps<SVGSVGElement>;

const stroke = {
  fill: "none",
  stroke: "currentColor",
  strokeLinecap: "round",
  strokeLinejoin: "round",
} as const;

export const SpeakerIcon = (props: IconProps) => (
  <svg width="16" height="16" viewBox="0 0 24 24" strokeWidth="1.7" {...stroke} {...props}>
    <path d="M4 9v6h4l5 4V5L8 9H4z" />
    <path d="M16.5 8.5a5 5 0 0 1 0 7M19 6a8.5 8.5 0 0 1 0 12" />
  </svg>
);

export const MicrophoneIcon = (props: IconProps) => (
  <svg width="16" height="16" viewBox="0 0 24 24" strokeWidth="1.7" {...stroke} {...props}>
    <rect x="9" y="3" width="6" height="11" rx="3" />
    <path d="M5 11a7 7 0 0 0 14 0M12 18v3" />
  </svg>
);

export const AppWindowIcon = (props: IconProps) => (
  <svg width="16" height="16" viewBox="0 0 24 24" strokeWidth="1.7" {...stroke} {...props}>
    <rect x="3" y="4" width="18" height="16" rx="3" />
    <path d="M3 9h18" />
  </svg>
);

export const ChevronDownIcon = ({ size = 10, ...props }: IconProps & { size?: number }) => (
  <svg width={size} height={size} viewBox="0 0 10 10" strokeWidth="1.3" {...stroke} {...props}>
    <path d="M2 3.5l3 3 3-3" />
  </svg>
);

export const BackIcon = (props: IconProps) => (
  <svg width="14" height="14" viewBox="0 0 14 14" strokeWidth="1.3" {...stroke} {...props}>
    <path d="M8.5 2.5 4 7l4.5 4.5" />
  </svg>
);

export const CloseIcon = (props: IconProps) => (
  <svg width="10" height="10" viewBox="0 0 10 10" strokeWidth="1.3" {...stroke} {...props}>
    <path d="M1 1l8 8M9 1 1 9" />
  </svg>
);

export const PlusIcon = (props: IconProps) => (
  <svg width="12" height="12" viewBox="0 0 12 12" strokeWidth="1.4" {...stroke} {...props}>
    <path d="M6 1v10M1 6h10" />
  </svg>
);

export const CheckIcon = (props: IconProps) => (
  <svg width="9" height="9" viewBox="0 0 10 10" strokeWidth="1.8" {...stroke} {...props}>
    <path d="M1.5 5.2 4 7.5l4.5-5" />
  </svg>
);

export const SettingsIcon = (props: IconProps) => (
  <svg width="16" height="16" viewBox="0 0 24 24" strokeWidth="1.6" {...stroke} {...props}>
    <path d="M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z" />
    <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" />
  </svg>
);

export const InfoIcon = (props: IconProps) => (
  <svg width="16" height="16" viewBox="0 0 24 24" strokeWidth="1.6" {...stroke} {...props}>
    <circle cx="12" cy="12" r="9" />
    <path d="M12 11v5M12 8h.01" />
  </svg>
);
