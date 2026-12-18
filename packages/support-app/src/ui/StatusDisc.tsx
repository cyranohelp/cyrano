import type { ReactNode } from "react";

interface Props {
  /**
   * Green says success, red failure, yellow attention or a step of
   * instructions, and raised an outcome that is neither.
   */
  colour: "green" | "red" | "yellow" | "raised";
  /** Small in lists, at 28; large above a page's title, at 96. */
  size: "small" | "large";
  /** The disc's icon or number, in ink, or in white on raised. */
  children: ReactNode;
}

/** A filled disc that says how something went, or numbers a step. */
export default function StatusDisc({ colour, size, children }: Props) {
  return (
    <span
      className={`status-disc status-disc-${size} status-disc-${colour}`}
      aria-hidden="true"
    >
      {children}
    </span>
  );
}
