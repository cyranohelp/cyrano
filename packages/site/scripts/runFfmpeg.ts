import { spawn } from "node:child_process";

/** Runs `ffmpeg` with `args`, writing `input` to its standard input. */
export default function runFfmpeg(
  args: string[],
  input?: Buffer,
): Promise<void> {
  return new Promise((resolve, reject) => {
    const ffmpeg = spawn("ffmpeg", ["-v", "error", "-y", ...args], {
      stdio: ["pipe", "inherit", "inherit"],
    });
    ffmpeg.on("error", reject);
    ffmpeg.on("close", (exitCode) =>
      exitCode === 0
        ? resolve()
        : reject(new Error(`ffmpeg exited with ${exitCode}`)),
    );
    ffmpeg.stdin.end(input);
  });
}
