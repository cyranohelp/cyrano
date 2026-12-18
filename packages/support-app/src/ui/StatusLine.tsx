import type { ReactNode } from "react";
import Icon from "./Icon.tsx";

interface Props {
  /**
   * Pending is the attention tone, with the spinner for its icon. Errors are
   * alerts, which assistive technologies say at once; the other tones are
   * statuses.
   */
  tone: "info" | "success" | "error" | "attention" | "pending";
  id?: string;
  children: ReactNode;
}

const ICONS = {
  info: "infoRing",
  success: "successRing",
  error: "errorRing",
  attention: "attentionRing",
} as const;

/**
 * A line of bold text in its tone's colour, after the tone's icon, under the
 * field or the button it concerns.
 */
export default function StatusLine({ tone, id, children }: Props) {
  return (
    <div
      id={id}
      className={`status-line tone-${tone === "pending" ? "attention" : tone}`}
      role={tone === "error" ? "alert" : "status"}
    >
      <span className="status-line-icon">
        {tone === "pending" ? (
          <span className="spinner" aria-hidden="true" />
        ) : (
          <Icon name={ICONS[tone]} size={20} strokeWidth={2.4} />
        )}
      </span>
      <span>{children}</span>
    </div>
  );
}
