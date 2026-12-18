import { useCallback, useSyncExternalStore } from "react";

/**
 * Whether the screen matches the media query `query`, kept as it changes: a
 * window resizes, a phone turns, or a mouse comes or goes.
 */
export default function useMediaQuery(query: string): boolean {
  const subscribe = useCallback(
    (onChange: () => void) => {
      const mediaQueryList = matchMedia(query);
      mediaQueryList.addEventListener("change", onChange);
      return () => mediaQueryList.removeEventListener("change", onChange);
    },
    [query],
  );
  return useSyncExternalStore(subscribe, () => matchMedia(query).matches);
}
