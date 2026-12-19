import type turnAnswer from "./turnAnswer.ts";

/** A model's answer on one screen of a case, as the case's columns show it. */
type AnsweredModel = ReturnType<typeof turnAnswer> & {
  /** The model's place in the overall table, from 0. */
  modelIndex: number;
  /** The model's name, as its provider writes it. */
  model: string;
  /** How the answer did, in a few words. */
  note: string;
  /** The image of what the desktop app shows for the answer, by `overlayName`. */
  overlayName: string;
};

export default AnsweredModel;
