import { useEffect, useRef, useState } from "react";
import type { PointerEvent, ReactNode } from "react";
import Icon from "../ui/Icon.tsx";

interface Props {
  /** What the toolbar is, for assistive technologies. */
  label: string;
  /** The handle's tooltip. */
  moveLabel: string;
  orientation: "vertical" | "horizontal";
  /**
   * Where the toolbar's centre goes until the helper drags it, from its
   * container's top left corner.
   */
  centre: Offset;
  children: ReactNode;
}

interface Offset {
  x: number;
  y: number;
}

/** A drag under way: where it started, and how far it may go each way. */
interface Drag {
  pointerX: number;
  pointerY: number;
  offset: Offset;
  minimum: Offset;
  maximum: Offset;
}

/**
 * A small toolbar that floats over the user's screen, centred on `centre` until
 * the helper drags it elsewhere, from anywhere but its buttons. It stays within
 * the window, and goes back to its place when the window resizes.
 */
export default function FloatingToolbar({
  label,
  moveLabel,
  orientation,
  centre,
  children,
}: Props) {
  const [offset, setOffset] = useState<Offset>({ x: 0, y: 0 });
  const drag = useRef<Drag | null>(null);

  useEffect(() => {
    const reset = () => setOffset({ x: 0, y: 0 });
    window.addEventListener("resize", reset);
    return () => window.removeEventListener("resize", reset);
  }, []);

  const startDrag = (event: PointerEvent<HTMLElement>) => {
    const toolbar = event.currentTarget;
    const container = toolbar.offsetParent;
    if (
      event.button !== 0 ||
      container === null ||
      (event.target as Element).closest("button") !== null
    ) {
      return;
    }
    toolbar.setPointerCapture(event.pointerId);
    const toolbarBounds = toolbar.getBoundingClientRect();
    const containerBounds = container.getBoundingClientRect();
    drag.current = {
      pointerX: event.clientX,
      pointerY: event.clientY,
      offset,
      minimum: {
        x: offset.x + containerBounds.left - toolbarBounds.left,
        y: offset.y + containerBounds.top - toolbarBounds.top,
      },
      maximum: {
        x: offset.x + containerBounds.right - toolbarBounds.right,
        y: offset.y + containerBounds.bottom - toolbarBounds.bottom,
      },
    };
  };

  const moveDrag = (event: PointerEvent<HTMLElement>) => {
    const started = drag.current;
    if (started === null) {
      return;
    }
    const within = (value: number, minimum: number, maximum: number) =>
      Math.min(maximum, Math.max(minimum, value));
    setOffset({
      x: within(
        started.offset.x + event.clientX - started.pointerX,
        started.minimum.x,
        started.maximum.x,
      ),
      y: within(
        started.offset.y + event.clientY - started.pointerY,
        started.minimum.y,
        started.maximum.y,
      ),
    });
  };

  const endDrag = () => {
    drag.current = null;
  };

  return (
    <aside
      className={`toolbar toolbar-${orientation}`}
      aria-label={label}
      style={{
        left: centre.x,
        top: centre.y,
        transform: `translate(calc(-50% + ${offset.x}px), calc(-50% + ${offset.y}px))`,
      }}
      onPointerDown={startDrag}
      onPointerMove={moveDrag}
      onPointerUp={endDrag}
      onPointerCancel={endDrag}
    >
      <div className="toolbar-handle" title={moveLabel}>
        <Icon name="grip" size={20} strokeWidth={3} />
      </div>
      {children}
    </aside>
  );
}
