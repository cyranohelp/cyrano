import type Language from "./languages/Language.ts";

/**
 * The text that every page shows, in each language. Each page's own text lives
 * in its content files, under `src/content/`.
 */
const translations: Record<
  Language,
  {
    languageName: string;
    openGraphLocale: string;
    openGraphImageDescription: string;
    skipLink: string;
    languageSwitcher: string;
    /** The footer's links, in as few words as they can be. */
    home: string;
    privacyPolicy: string;
    benchmarks: string;
    /** Before the name of who makes Cyrano. */
    creditCaption: string;
    notFoundTitle: string;
    notFoundText: string;
    notFoundHomeLink: string;
  }
> = {
  en: {
    languageName: "English",
    openGraphLocale: "en_GB",
    openGraphImageDescription:
      "Cyrano, a yellow mascot with a big nose that points like an arrow.",
    skipLink: "Skip to content",
    languageSwitcher: "Language",
    home: "Home",
    privacyPolicy: "Privacy",
    benchmarks: "Benchmarks",
    creditCaption: "by",
    notFoundTitle: "This page doesn't exist.",
    notFoundText: "Cyrano looked everywhere, but he couldn't find it.",
    notFoundHomeLink: "Go to the home page",
  },
  it: {
    languageName: "Italiano",
    openGraphLocale: "it_IT",
    openGraphImageDescription:
      "Cyrano, una mascotte gialla con un grande naso che indica come una freccia.",
    skipLink: "Vai al contenuto",
    languageSwitcher: "Lingua",
    home: "Home",
    privacyPolicy: "Privacy",
    benchmarks: "Benchmark",
    creditCaption: "di",
    notFoundTitle: "Questa pagina non esiste.",
    notFoundText: "Cyrano ha cercato dappertutto, ma non l'ha trovata.",
    notFoundHomeLink: "Vai alla pagina iniziale",
  },
  lt: {
    languageName: "Lietuvių",
    openGraphLocale: "lt_LT",
    openGraphImageDescription:
      "Cyrano – geltonas personažas didele nosimi, kuri rodo kaip rodyklė.",
    skipLink: "Pereiti prie turinio",
    languageSwitcher: "Kalba",
    home: "Pradžia",
    privacyPolicy: "Privatumas",
    benchmarks: "Palyginimai",
    creditCaption: "sukūrė",
    notFoundTitle: "Tokio puslapio nėra.",
    notFoundText: "Cyrano ieškojo visur, bet jo nerado.",
    notFoundHomeLink: "Eiti į pradžios puslapį",
  },
  es: {
    languageName: "Español",
    openGraphLocale: "es_ES",
    openGraphImageDescription:
      "Cyrano, una mascota amarilla con una gran nariz que señala como una flecha.",
    skipLink: "Ir al contenido",
    languageSwitcher: "Idioma",
    home: "Inicio",
    privacyPolicy: "Privacidad",
    benchmarks: "Benchmarks",
    creditCaption: "por",
    notFoundTitle: "Esta página no existe.",
    notFoundText:
      "Cyrano ha buscado por todas partes, pero no la ha encontrado.",
    notFoundHomeLink: "Ir a la página de inicio",
  },
  fr: {
    languageName: "Français",
    openGraphLocale: "fr_FR",
    openGraphImageDescription:
      "Cyrano, une mascotte jaune au grand nez qui pointe comme une flèche.",
    skipLink: "Aller au contenu",
    languageSwitcher: "Langue",
    home: "Accueil",
    privacyPolicy: "Confidentialité",
    benchmarks: "Benchmarks",
    creditCaption: "par",
    notFoundTitle: "Cette page n’existe pas.",
    notFoundText: "Cyrano a cherché partout, mais il ne l’a pas trouvée.",
    notFoundHomeLink: "Aller à la page d’accueil",
  },
  de: {
    languageName: "Deutsch",
    openGraphLocale: "de_DE",
    openGraphImageDescription:
      "Cyrano, ein gelbes Maskottchen mit einer großen Nase, die wie ein Pfeil zeigt.",
    skipLink: "Zum Inhalt springen",
    languageSwitcher: "Sprache",
    home: "Startseite",
    privacyPolicy: "Datenschutz",
    benchmarks: "Benchmarks",
    creditCaption: "von",
    notFoundTitle: "Diese Seite gibt es nicht.",
    notFoundText: "Cyrano hat überall gesucht, sie aber nicht gefunden.",
    notFoundHomeLink: "Zur Startseite",
  },
  pt: {
    languageName: "Português",
    openGraphLocale: "pt_PT",
    openGraphImageDescription:
      "O Cyrano, uma mascote amarela com um grande nariz que aponta como uma seta.",
    skipLink: "Saltar para o conteúdo",
    languageSwitcher: "Idioma",
    home: "Início",
    privacyPolicy: "Privacidade",
    benchmarks: "Benchmarks",
    creditCaption: "por",
    notFoundTitle: "Esta página não existe.",
    notFoundText: "O Cyrano procurou por todo o lado, mas não a encontrou.",
    notFoundHomeLink: "Ir para a página inicial",
  },
  pl: {
    languageName: "Polski",
    openGraphLocale: "pl_PL",
    openGraphImageDescription:
      "Cyrano, żółta maskotka z dużym nosem, który wskazuje jak strzałka.",
    skipLink: "Przejdź do treści",
    languageSwitcher: "Język",
    home: "Start",
    privacyPolicy: "Prywatność",
    benchmarks: "Benchmarki",
    creditCaption: "autor:",
    notFoundTitle: "Ta strona nie istnieje.",
    notFoundText: "Cyrano szukał wszędzie, ale jej nie znalazł.",
    notFoundHomeLink: "Przejdź do strony głównej",
  },
};

export default translations;
