import { useEffect, useState } from "react";

/**
 * How long the remote support session has lasted, as `4:12` or `1:04:12`,
 * counted each second from `connectedAt`, or an empty text before it connects.
 */
export default function useRemoteSupportSessionDuration(
  connectedAt: number | null,
): string {
  const [now, setNow] = useState(Date.now());

  useEffect(() => {
    const interval = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(interval);
  }, []);

  if (connectedAt === null) {
    return "";
  }
  const seconds = Math.max(0, Math.floor((now - connectedAt) / 1000));
  const twoDigits = (value: number) => String(value).padStart(2, "0");
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor(seconds / 60) % 60;
  return hours > 0
    ? `${hours}:${twoDigits(minutes)}:${twoDigits(seconds % 60)}`
    : `${minutes}:${twoDigits(seconds % 60)}`;
}
