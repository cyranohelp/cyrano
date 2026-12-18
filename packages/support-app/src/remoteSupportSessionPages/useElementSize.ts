import { useEffect, useState } from "react";

interface Size {
  width: number;
  height: number;
}

/**
 * The inner size of `element`, kept as it changes: a window resizes, or a phone
 * turns. Zero until the element is there.
 */
export default function useElementSize(element: HTMLElement | null): Size {
  const [size, setSize] = useState<Size>({ width: 0, height: 0 });

  useEffect(() => {
    if (element === null) {
      return;
    }
    const resizeObserver = new ResizeObserver(() =>
      setSize({ width: element.clientWidth, height: element.clientHeight }),
    );
    resizeObserver.observe(element);
    return () => resizeObserver.disconnect();
  }, [element]);

  return size;
}
