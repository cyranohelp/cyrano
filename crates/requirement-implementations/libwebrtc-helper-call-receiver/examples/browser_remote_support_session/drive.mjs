// Drives a remote support session between the example `browser_remote_support_session` and
// support-app.html in Playwright's Chromium, with its fake microphone, and
// prints what each side received. A development tool, not a test: the QA
// never runs it. From the repository's root, after
// `cargo build -p cyrano-libwebrtc-helper-call-receiver --example browser_remote_support_session`:
//
//   node crates/requirement-implementations/libwebrtc-helper-call-receiver/examples/browser_remote_support_session/drive.mjs [--muted]
//
// `--muted`, passed on to the example, keeps the microphone closed: without
// the permission to use it, macOS holds the remote support session until the user answers.
//
// It borrows the support app's Playwright and its Chromium
// (`pnpm --filter @cyrano/support-app exec playwright install chromium`).
import { spawn } from "node:child_process";
import { createRequire } from "node:module";
import path from "node:path";
import readline from "node:readline";
import { fileURLToPath, pathToFileURL } from "node:url";

const exampleFolder = path.dirname(fileURLToPath(import.meta.url));
const repositoryRoot = path.resolve(exampleFolder, "../../../../..");
const { chromium } = createRequire(
  path.join(repositoryRoot, "packages/support-app/package.json"),
)("playwright");

const muted = process.argv.includes("--muted");
const desktopApp = spawn(
  path.join(
    repositoryRoot,
    "target/debug/examples/browser_remote_support_session",
  ),
  muted ? ["--muted"] : [],
  { stdio: ["pipe", "pipe", "inherit"] },
);
const desktopAppLines = [];
const lineWaiters = [];
readline.createInterface({ input: desktopApp.stdout }).on("line", (line) => {
  const message = JSON.parse(line);
  console.log(
    "desktop app:",
    line.length > 200 ? `${line.slice(0, 200)}…` : line,
  );
  desktopAppLines.push(message);
  for (const waiter of [...lineWaiters]) {
    if (waiter.matches(message)) {
      lineWaiters.splice(lineWaiters.indexOf(waiter), 1);
      waiter.resolve(message);
    }
  }
});

/** The desktop app's first line that `matches`, among those to come or past. */
function desktopAppLine(matches, timeoutMilliseconds = 20_000) {
  const past = desktopAppLines.find(matches);
  if (past) {
    return Promise.resolve(past);
  }
  return new Promise((resolve, reject) => {
    lineWaiters.push({ matches, resolve });
    setTimeout(
      () => reject(new Error(`no such line from the desktop app: ${matches}`)),
      timeoutMilliseconds,
    );
  });
}

function sendToDesktopApp(message) {
  desktopApp.stdin.write(`${JSON.stringify(message)}\n`);
}

function wait(milliseconds) {
  return new Promise((resolve) => setTimeout(resolve, milliseconds));
}

function check(description, passed, detail) {
  console.log(`${passed ? "PASS" : "FAIL"} ${description}`, detail ?? "");
}

/** Checks the screen's video and both voices, in the browser's report. */
function checkMedia(report) {
  check(
    "the browser receives the screen at most 1920 pixels wide",
    report.videoWidth > 0 && report.videoWidth <= 1920,
    `${report.videoWidth}x${report.videoHeight}`,
  );
  check(
    "the browser renders several frames of the screen",
    report.renderedFrames >= 5,
    report.renderedFrames,
  );
  console.log(
    "the colours at the centres of the screen's quadrants:",
    JSON.stringify(report.quadrantColours),
  );
  // A muted microphone stays closed, and sends nothing.
  check(
    muted
      ? "the browser receives no audio from the muted desktop app"
      : "the browser receives the desktop app's microphone",
    muted
      ? !(report.audioInbound?.packetsReceived > 0)
      : report.audioInbound?.packetsReceived > 0,
    JSON.stringify(report.audioInbound),
  );
  check(
    "the desktop app reports receiving the browser's microphone",
    report.audioRemoteInbound?.roundTripTimeMeasurements > 0 &&
      report.audioRemoteInbound.packetsLost === 0,
    JSON.stringify(report.audioRemoteInbound),
  );
}

/**
 * Checks that the desktop app converts the pointer, a rectangle twice as wide
 * as tall in fractions of a screen of any size, and its clearing.
 */
async function checkPointer(page) {
  for (const pointer of [{ x: 0.25, y: 0.5, width: 0.5, height: 0.25 }, null]) {
    page.evaluate((sent) => window.sendPointer(sent), pointer);
    const pointerLine = await desktopAppLine(
      (message) =>
        message.type === "state" &&
        message.state === "connected" &&
        (pointer === null
          ? message.pointer === null
          : message.pointer !== null &&
            Math.abs(message.pointer.x * 2 - message.pointer.width) < 1),
      5_000,
    ).catch(() => undefined);
    check(
      `the desktop app reports the pointer ${JSON.stringify(pointer)}`,
      pointerLine !== undefined,
      JSON.stringify(pointerLine?.pointer),
    );
  }
}

/** Checks that the desktop app learns when the helper's microphone is off. */
async function checkHelperMicrophone(page) {
  page.evaluate(() => window.sendMicrophone(false));
  const mutedLine = await desktopAppLine(
    (message) =>
      message.type === "state" &&
      message.state === "connected" &&
      message.helperMicrophoneOn === false,
    5_000,
  ).catch(() => undefined);
  check(
    "the desktop app reports the helper's microphone off",
    mutedLine !== undefined,
  );
}

/**
 * Checks that the desktop app tells the browser whether the user's microphone
 * is on: off when it starts muted.
 */
async function checkUserMicrophone(page) {
  const expected = JSON.stringify({ on: !muted });
  const userMicrophoneMessages = await page.evaluate(() =>
    window.userMicrophoneMessages(),
  );
  check(
    `the browser learns the user's microphone ${muted ? "off" : "on"}`,
    userMicrophoneMessages.at(-1) === expected,
    JSON.stringify(userMicrophoneMessages),
  );
}

/** Prints the voice's energy that the browser receives while muted. */
async function printMutedEnergy(page, firstReport) {
  sendToDesktopApp({ type: "mute" });
  await wait(2_000);
  const mutedStart = await page.evaluate(() => window.report());
  await wait(2_000);
  const mutedEnd = await page.evaluate(() => window.report());
  console.log(
    "audio energy received while muted:",
    mutedEnd.audioInbound.totalAudioEnergy -
      mutedStart.audioInbound.totalAudioEnergy,
    "before muting:",
    firstReport.audioInbound.totalAudioEnergy,
  );
  sendToDesktopApp({ type: "unmute" });
}

const browser = await chromium.launch({
  args: [
    "--use-fake-ui-for-media-stream",
    "--use-fake-device-for-media-stream",
    "--autoplay-policy=no-user-gesture-required",
  ],
});
try {
  const page = await browser.newPage();
  page.on("console", (message) => console.log("browser:", message.text()));
  await page.goto(
    pathToFileURL(path.join(exampleFolder, "support-app.html")).href,
  );

  const offer = await desktopAppLine((message) => message.type === "offer");
  const answerSdp = await page.evaluate(
    (offerSdp) => window.answerOffer(offerSdp),
    offer.sdp,
  );
  sendToDesktopApp({ type: "answer", sdp: answerSdp });
  await desktopAppLine(
    (message) => message.type === "state" && message.state === "connected",
  );
  check("the desktop app reports the remote support session connected", true);

  await wait(4_000);
  const firstReport = await page.evaluate(() => window.report());
  console.log("report:", JSON.stringify(firstReport, null, 2));
  checkMedia(firstReport);
  await checkPointer(page);
  await checkHelperMicrophone(page);
  await checkUserMicrophone(page);
  if (!muted) {
    await printMutedEnergy(page, firstReport);
  }

  page.evaluate(() => window.endRemoteSupportSession());
  sendToDesktopApp({ type: "end" });
  await desktopAppLine(
    (message) => message.type === "state" && message.state === "ended",
  );
  check(
    "the desktop app reports the remote support session ended when the browser ends it",
    true,
  );
} catch (error) {
  check("the remote support session", false, error.message);
} finally {
  await browser.close();
  desktopApp.stdin.end();
}
