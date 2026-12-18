import type CommonTexts from "./CommonTexts.ts";
import type KeyTexts from "./KeyTexts.ts";
import type Language from "./Language.ts";
import type RemoteSupportSessionTexts from "./RemoteSupportSessionTexts.ts";
import type RoomTexts from "./RoomTexts.ts";

/** Everything that the support app shows, in one language. */
interface Texts {
  language: Language;
  common: CommonTexts;
  key: KeyTexts;
  room: RoomTexts;
  remoteSupportSession: RemoteSupportSessionTexts;
}

export default Texts;
