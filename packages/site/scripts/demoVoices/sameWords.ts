/**
 * The words of `text`, in lower case, without accents, apostrophes and hyphens,
 * which transcripts write as they like: "l’e-mail" and "l'email" are one word.
 */
function words(text: string): string[] {
  return text
    .normalize("NFD")
    .replaceAll(/\p{M}/gu, "")
    .toLocaleLowerCase()
    .replaceAll(/[-'’]/g, "")
    .split(/[^\p{L}\p{N}]+/u)
    .filter((word) => word !== "");
}

/** Whether `first` becomes `second` with one letter added, removed or changed. */
function withinOneLetter(first: string, second: string): boolean {
  if (Math.abs(first.length - second.length) > 1) {
    return false;
  }
  let start = 0;
  while (start < first.length && first[start] === second[start]) {
    start++;
  }
  let firstEnd = first.length;
  let secondEnd = second.length;
  while (
    firstEnd > start &&
    secondEnd > start &&
    first[firstEnd - 1] === second[secondEnd - 1]
  ) {
    firstEnd--;
    secondEnd--;
  }
  return firstEnd - start <= 1 && secondEnd - start <= 1;
}

/**
 * Whether a transcript has the words of the text that was read, whatever their
 * punctuation. Each word may differ by a letter, as homophones do, such as the
 * French "mer" and "mère", which the transcript cannot tell apart.
 */
export default function sameWords(text: string, transcript: string): boolean {
  const textWords = words(text);
  const transcriptWords = words(transcript);
  return (
    textWords.length === transcriptWords.length &&
    textWords.every((textWord, wordIndex) =>
      withinOneLetter(textWord, transcriptWords[wordIndex] ?? ""),
    )
  );
}
