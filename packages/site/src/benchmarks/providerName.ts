import type Benchmark from "./Benchmark.ts";

/**
 * The AI providers' names, as the providers write them, which no language
 * translates: Google's AI is "Google Gemini".
 */
const providerNames: Record<Benchmark["models"][number]["provider"], string> = {
  openai: "OpenAI",
  gemini: "Google Gemini",
};

/** The name of the AI provider `provider`. */
export default function providerName(
  provider: Benchmark["models"][number]["provider"],
): string {
  return providerNames[provider];
}
