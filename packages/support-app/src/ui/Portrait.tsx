interface Props {
  name: string;
  /** The user's photo, as an object URL, or none for their initial. */
  photoUrl?: string | null;
  /**
   * The design system's portrait sizes: 32 in the header and the toolbars, 60
   * in choices, 96 in pages.
   */
  size: 32 | 60 | 96;
}

/**
 * The user's portrait: their photo, or the initial of their name in yellow, on
 * a square rounded by a quarter of its side, edged so that it shows on a
 * surface.
 */
export default function Portrait({ name, photoUrl = null, size }: Props) {
  const className = `portrait portrait-${size}`;
  if (photoUrl !== null) {
    return (
      <img
        className={className}
        src={photoUrl}
        alt=""
        aria-hidden="true"
        width={size}
        height={size}
      />
    );
  }
  return (
    <div className={`${className} portrait-initial`} aria-hidden="true">
      {Array.from(name.trim())[0]?.toUpperCase() ?? ""}
    </div>
  );
}
