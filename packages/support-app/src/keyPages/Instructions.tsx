import StatusDisc from "../ui/StatusDisc.tsx";

interface Props {
  title: string;
  /**
   * Each instruction in parts, of which the second, the fourth and so on are in
   * bold.
   */
  instructions: string[][];
}

/**
 * Numbered instructions on a card under their title, each with its number in a
 * small yellow disc.
 */
export default function Instructions({ title, instructions }: Props) {
  return (
    <section className="instructions">
      <h2 className="instructions-title">{title}</h2>
      <ol className="instructions-list">
        {instructions.map((parts, index) => (
          // The instructions are fixed text, never reordered.
          <li key={index} className="instruction">
            <StatusDisc colour="yellow" size="small">
              {index + 1}
            </StatusDisc>
            <span>
              {parts.map((part, partIndex) =>
                partIndex % 2 === 1 ? (
                  <strong key={partIndex}>{part}</strong>
                ) : (
                  part
                ),
              )}
            </span>
          </li>
        ))}
      </ol>
    </section>
  );
}
