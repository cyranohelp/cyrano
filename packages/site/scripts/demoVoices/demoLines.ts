import type DemoLine from "./DemoLine.ts";
import type SpokenContent from "./SpokenContent.ts";
import type TitledText from "./TitledText.ts";

/**
 * What a request sounds like: the site breaks it into lines for the speech
 * bubble.
 */
function spokenRequest(request: string): string {
  return request.replaceAll("\n", " ");
}

/**
 * A step or an indication as the desktop app reads it aloud, in
 * `crates/ai-support-session/src/logic/spoken_text.rs`: its title as a
 * sentence, then its text.
 */
function spokenTitledText(titledText: TitledText): string {
  const sentence = /[.!?…:]$/.test(titledText.title)
    ? titledText.title
    : `${titledText.title}.`;
  return `${sentence} ${titledText.text}`;
}

/** Every line that the demos say, in one language. */
export default function demoLines(spokenContent: SpokenContent): DemoLine[] {
  const { desktopApp } = spokenContent.guideDemo;
  return [
    {
      demoName: "guide",
      clipName: "request",
      speaker: "user",
      text: spokenRequest(spokenContent.request),
    },
    {
      demoName: "guide",
      clipName: "first-step",
      speaker: "cyrano",
      text: spokenTitledText(desktopApp.firstStep),
    },
    {
      demoName: "guide",
      clipName: "second-step",
      speaker: "cyrano",
      text: spokenTitledText(desktopApp.secondStep),
    },
    {
      demoName: "guide",
      clipName: "done",
      speaker: "cyrano",
      text: `${desktopApp.done} ${desktopApp.doneDetail}`,
    },
    {
      demoName: "scam",
      clipName: "request",
      speaker: "user",
      text: spokenRequest(spokenContent.scamDemo.request),
    },
    {
      demoName: "scam",
      clipName: "caution",
      speaker: "cyrano",
      text: spokenTitledText(spokenContent.scamDemo.desktopApp),
    },
    {
      demoName: "error",
      clipName: "request",
      speaker: "user",
      text: spokenRequest(spokenContent.errorDemo.request),
    },
    {
      demoName: "error",
      clipName: "explanation",
      speaker: "cyrano",
      text: spokenTitledText(spokenContent.errorDemo.desktopApp),
    },
    {
      demoName: "remote-support",
      clipName: "request",
      speaker: "user",
      text: spokenRequest(spokenContent.remoteSupportDemo.request),
    },
    {
      demoName: "remote-support",
      clipName: "reply",
      speaker: "helper",
      text: spokenContent.remoteSupportDemo.reply,
    },
  ];
}
