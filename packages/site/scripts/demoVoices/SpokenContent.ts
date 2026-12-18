import type TitledText from "./TitledText.ts";

/**
 * The fields of a language's `src/content/home/<language>.toml` that the demos
 * say aloud.
 */
export default interface SpokenContent {
  request: string;
  guideDemo: {
    desktopApp: {
      firstStep: TitledText;
      secondStep: TitledText;
      done: string;
      doneDetail: string;
    };
  };
  scamDemo: { request: string; desktopApp: TitledText };
  errorDemo: { request: string; desktopApp: TitledText };
  remoteSupportDemo: { request: string; reply: string };
}
