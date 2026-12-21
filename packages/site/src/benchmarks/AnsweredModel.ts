import type turnAnswer from "./turnAnswer.ts";

/** A model's answer on one screen of a case, as the case's columns show it. */
type AnsweredModel = ReturnType<typeof turnAnswer> & {
  /** The model's place in the summary table, from 0. */
  modelIndex: number;
  /** The model's name, as its provider writes it. */
  model: string;
  /**
   * How the answer did, in a few words; none where the model missed the case on
   * an earlier screen than this one, which the row says instead.
   */
  note: string | null;
  /** The scene image of the answer, by `sceneImageName`. */
  sceneImageName: string;
};

export default AnsweredModel;
