import modelName from "./modelName.ts";

/**
 * The benchmarked models' names without their family, which the provider's logo
 * beside them already says, by their IDs: for a phone's narrow table.
 */
const modelShortNames: Record<string, string> = {
  "gpt-6.1-terra": "6.1 Terra",
  "gpt-6.2-sol": "6.2 Sol",
  "gpt-6.3-astra": "6.3 Astra",
  "gemini-4-neon": "Neon",
  "gemini-helium": "Helium",
  // The same model, by the ID of an earlier run.
  "gemini-4-helium": "Helium",
  "gemini-3.8-flash": "3.8 Flash",
};

/**
 * The short name of the model with the ID `model`: its full name where it has
 * none.
 */
export default function modelShortName(model: string): string {
  return modelShortNames[model] ?? modelName(model);
}
