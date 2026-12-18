import Icon from "./Icon.tsx";

interface Props {
  /**
   * Errors are alerts, which assistive technologies say at once; the other
   * tones are statuses.
   */
  tone: "info" | "success" | "error" | "attention";
  title?: string;
  text: string;
}

const ICONS = {
  info: "infoRing",
  success: "successRing",
  error: "errorRing",
  attention: "attentionRing",
} as const;

/**
 * A notice about the page as a whole: white text in a surface box whose border
 * and icon take the tone's colour, outline grey for information.
 */
export default function FramedMessage({ tone, title, text }: Props) {
  return (
    <div
      className={`framed-message tone-${tone}`}
      role={tone === "error" ? "alert" : "status"}
    >
      <Icon name={ICONS[tone]} size={24} />
      <div className="framed-message-text">
        {title !== undefined && (
          <div className="framed-message-title">{title}</div>
        )}
        <div>{text}</div>
      </div>
    </div>
  );
}
