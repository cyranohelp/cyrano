use super::SpokenText;

// Cyrano speaks of himself in the masculine, and his name stays undeclined,
// as brand names ending in -o do.
pub(super) const POLISH: SpokenText = SpokenText {
    not_heard: "Nie dosłyszałem. Spróbujmy jeszcze raz: mów powoli, blisko komputera.",
    still_looking: "Chwileczkę, jeszcze patrzę na ekran: zaczekaj na moją odpowiedź.",
    cannot_help: "Nie mogę ci w tym pomóc. Spróbuj zapytać mnie inaczej.",
    done: "Gotowe!",
    caution_warning: "Uwaga.",
    manual_step_next_hint_template: "Gdy skończysz, kliknij „{next_button_label}”.",
    click_step_next_hint_template: "Gdy klikniesz, naciśnij mój przycisk „{next_button_label}”.",
    one_suggested_action_template: "{label}?",
    two_suggested_actions_template: "{first}, czy {second}?",
    allowance_exhausted: "Limit na ten miesiąc się wyczerpał. Pomogę ci znowu w przyszłym miesiącu.",
    desktop_app_outdated: "Ta wersja Cyrano już nie działa. Pobierz nową ze strony cyrano.help.",
    signed_out: "Musisz zalogować się ponownie w ustawieniach Cyrano.",
    no_plan: "Twoje konto nie ma planu. Wpisz kod zaproszenia w ustawieniach Cyrano.",
    conversation_expired: "Minęło zbyt dużo czasu. Zapytaj mnie jeszcze raz.",
    provider_key_refused: "Dostawca AI odrzucił twój klucz. Sprawdź go w ustawieniach Cyrano.",
    reasoning_level_refused: "Dostawca AI nie akceptuje wybranego poziomu rozumowania dla tego modelu. Wybierz inny w ustawieniach Cyrano.",
    screen_not_shared: "Nie widzę ekranu. Żeby ci pomóc, muszę go widzieć: spróbuj ponownie i go udostępnij.",
    other_screen_shared: "Widzę drugi ekran. Spróbuj ponownie i wybierz ekran, na którym jestem.",
    other: "Coś poszło nie tak. Spróbuj ponownie za chwilę.",
};
