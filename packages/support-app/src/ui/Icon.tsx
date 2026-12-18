const HANDSET =
  "M5 3.5h3.5l2 4.5-2.3 1.4a10 10 0 0 0 4.4 4.4L14 11.5l4.5 2V17a2 2 0 0 1-2 2A14.5 14.5 0 0 1 3 5.5a2 2 0 0 1 2-2z";

/** The strokes of each icon of the canvas, on a 24 by 24 grid. */
const STROKES = {
  plus: <path d="M12 5v14M5 12h14" />,
  chevron: <path d="M9 6l6 6-6 6" />,
  arrowRight: <path d="M5 12h14M13 6l6 6-6 6" />,
  check: <path d="M5 12.5l4.5 4.5L19 7.5" />,
  cross: <path d="M6 6l12 12M18 6L6 18" />,
  exclamation: <path d="M12 5v9M12 19h.01" />,
  /** The status line's icons: a ring around their tone's sign. */
  infoRing: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 11v6M12 7.5h.01" />
    </>
  ),
  successRing: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M8 12.5l3 3 5-6" />
    </>
  ),
  errorRing: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M9 9l6 6M15 9l-6 6" />
    </>
  ),
  attentionRing: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 7v6M12 16.5h.01" />
    </>
  ),
  lock: (
    <>
      <rect x="5" y="11" width="14" height="10" rx="2" />
      <path d="M8 11V8a4 4 0 0 1 8 0v3" />
    </>
  ),
  handset: <path d={HANDSET} />,
  handsetDown: <path transform="rotate(135 12 12)" d={HANDSET} />,
  /** A dashed box, crossed out: removing the box that the helper drew. */
  clearPointer: (
    <>
      <rect x="3" y="5" width="18" height="14" rx="2" strokeDasharray="3 3" />
      <path d="M9.5 9.5l5 5M14.5 9.5l-5 5" />
    </>
  ),
  microphone: (
    <>
      <rect x="9" y="3" width="6" height="11" rx="3" />
      <path d="M5 11a7 7 0 0 0 14 0M12 18v3" />
    </>
  ),
  microphoneOff: (
    <>
      <rect x="9" y="3" width="6" height="11" rx="3" />
      <path d="M5 11a7 7 0 0 0 14 0M12 18v3M4 4l16 16" />
    </>
  ),
  /** A keypad's ten dots, drawn 3.4 wide: having a code. */
  keypad: (
    <path d="M6 5h.01M12 5h.01M18 5h.01M6 11h.01M12 11h.01M18 11h.01M6 17h.01M12 17h.01M18 17h.01M12 22h.01" />
  ),
  /** Having a key. */
  key: (
    <>
      <circle cx="8" cy="16" r="4.5" />
      <path d="M11.2 12.8L20 4M16.5 7.5l2.5 2.5M14 10l2 2" />
    </>
  ),
  /** A bin: removing a saved name. */
  bin: <path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13" />,
  /** Six dots: what moves the floating toolbar. */
  grip: <path d="M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01" />,
};

interface Props {
  name: keyof typeof STROKES;
  size: number;
  strokeWidth?: number;
}

/** An icon of the canvas, drawn in the current colour. */
export default function Icon({ name, size, strokeWidth = 2.2 }: Props) {
  return (
    <svg
      aria-hidden="true"
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={strokeWidth}
      strokeLinecap="round"
      strokeLinejoin="round"
      focusable="false"
    >
      {STROKES[name]}
    </svg>
  );
}
