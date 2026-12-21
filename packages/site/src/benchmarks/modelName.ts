/** The benchmarked models' names, as their providers write them, by their IDs. */
const modelNames: Record<string, string> = {
  "gpt-6.1-terra": "GPT-6.1 Terra",
  "gpt-6.2-sol": "GPT-6.2 Sol",
  "gpt-6.3-astra": "GPT-6.3 Astra",
  "gemini-4-neon": "Gemini Neon",
  "gemini-helium": "Gemini Helium",
  // The same model, by the ID of an earlier run.
  "gemini-4-helium": "Gemini Helium",
  "gemini-3.8-flash": "Gemini 3.8 Flash",
};

/**
 * The name of the model with the ID `model`. A model benchmarked before its
 * name is added here shows its ID, which still names it exactly.
 */
export default function modelName(model: string): string {
  return modelNames[model] ?? model;
}
