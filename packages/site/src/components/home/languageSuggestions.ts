import type Language from "../../languages/Language.ts";

/**
 * The banner on the default language's home page that suggests another
 * language, written in the language it suggests: the link to the site in that
 * language, and the label of the button that dismisses it.
 */
const languageSuggestions: Record<
  Exclude<Language, "en">,
  { link: string; dismissal: string }
> = {
  it: {
    link: "Vai alla versione italiana del sito.",
    dismissal: "No, grazie",
  },
  lt: {
    link: "Eiti į lietuvišką svetainės versiją.",
    dismissal: "Ne, ačiū",
  },
  es: {
    link: "Ir a la versión en español del sitio.",
    dismissal: "No, gracias",
  },
  fr: {
    link: "Aller à la version française du site.",
    dismissal: "Non, merci",
  },
  de: {
    link: "Zur deutschen Version der Website.",
    dismissal: "Nein, danke",
  },
  pt: {
    link: "Ir para a versão portuguesa do site.",
    dismissal: "Não, obrigado",
  },
  pl: {
    link: "Przejdź do polskiej wersji strony.",
    dismissal: "Nie, dziękuję",
  },
};

export default languageSuggestions;
