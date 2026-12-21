---
title: "Polityka prywatności"
description:
  "Dokąd trafiają twój ekran, twój głos i twoje dane, gdy korzystasz z Cyrano: w
  skrócie i szczegółowo."
updated: "Grudzień 2026"
heading: "Twoja prywatność"
aiSupport:
  heading: "Gdy prosisz Cyrano o pomoc"
  diagram:
    computer: "Twój komputer"
    aiProvider: "Twój dostawca AI"
    aiProviders: "OpenAI lub Google Gemini"
    toAiProvider:
      screenshots: "Zrzuty ekranu"
      voice: "Głos"
      memory: "Pamięć"
      accessibleName:
        "Z twojego komputera do twojego dostawcy AI: zrzuty ekranu, głos i
        pamięć"
    facts:
      when: "Tylko gdy prosisz o pomoc."
      where: "Nic nie trafia do nas."
  questions:
    - question: "Czy Cyrano patrzy na mój ekran?"
      answer:
        "Tylko gdy prosisz go o pomoc. Patrzy na twój ekran, żeby znaleźć
        następny krok, i przestaje, gdy skończysz. Przez resztę czasu, chyba że
        odbierzesz połączenie od pomocnika, nie patrzy i nie słucha."
    - question: "Kto widzi, co pokazuję i mówię?"
      answer:
        "Tylko wybrany przez ciebie dostawca AI, OpenAI lub Google Gemini, z
        twoim własnym kluczem. Trafia to prosto z twojego komputera do niego i
        nigdy nie trafia do nas."
    - question: "Czy dostawca AI to przechowuje?"
      answer:
        "Gdy skończysz, Cyrano usuwa rozmowę z OpenAI. Gemini nie przechowuje
        żadnej rozmowy do usunięcia, ale w bezpłatnym planie Gemini firma Google
        może, zależnie od tego, gdzie mieszkasz, wykorzystywać to, co wysyłasz,
        do ulepszania swoich produktów; w płatnym planie – nie. To, co jeszcze
        przechowują po swojej stronie, na przykład logi, zależy od ich własnych
        warunków."
    - question: "Co Cyrano pamięta?"
      answer:
        "Twoje prośby i to, jak poszło, przez 7 dni, żeby następnym razem lepiej
        cię rozumieć. Ta pamięć zostaje na twoim komputerze i trafia do dostawcy
        AI tylko wtedy, gdy znowu prosisz o pomoc. W ustawieniach możesz
        zmienić, jak długo trwa, wyłączyć ją albo sprawić, że Cyrano zapomni
        wszystko."
    - question: "Czy Cyrano może klikać lub pisać za mnie?"
      answer: "Nie. Pokazuje ci, gdzie kliknąć, a klikasz ty."
remoteSupport:
  heading: "Gdy dzwoni do ciebie pomocnik"
  diagram:
    relayServer: "Nasz serwer pośredniczący"
    relayServerRole: "Łączy rozmowę, *nie może* odczytać wiadomości"
    helperCall:
      label: "Dzwoni"
      accessibleName:
        "Od twojego pomocnika do naszego serwera pośredniczącego: połączenie"
    ring:
      label: "Komputer dzwoni"
      accessibleName:
        "Od naszego serwera pośredniczącego do twojego komputera: twój komputer
        dzwoni"
    screenAndVoice:
      screen: "Twój ekran"
      conjunction: "i"
      voice: "twój głos"
      accessibleName:
        "Z twojego komputera do twojego pomocnika: twój ekran i twój głos,
        zaszyfrowane"
    voiceAndPointer:
      voice: "Jego głos"
      conjunction: "i"
      pointer: "jego wskaźnik"
      accessibleName:
        "Od twojego pomocnika do twojego komputera: jego głos i jego wskaźnik,
        zaszyfrowane"
    computer: "Twój komputer"
    helper: "Twój pomocnik"
    facts:
      when: "Tylko po odebraniu"
      how: "Zaszyfrowane"
      where: "Nigdy przez nasz serwer"
  questions:
    - question: "Kto może do mnie dzwonić?"
      answer:
        "Tylko osoby dodane przez ciebie jako pomocnicy: każda wpisała kod,
        który pokazał ci twój komputer. Nikt inny nie może do ciebie dzwonić,
        nawet my."
    - question: "Czy pomocnik może zobaczyć mój ekran bez mojej wiedzy?"
      answer:
        "Nie. Twój komputer dzwoni i nic nie jest udostępniane, dopóki nie
        odbierzesz. Wtedy widzi twój ekran i cię słyszy, może wskazywać różne
        rzeczy, ale nie może klikać ani pisać. Możesz się rozłączyć w każdej
        chwili."
    - question: "Czy połączenie przechodzi przez wasze serwery?"
      answer:
        "Nie. Twój ekran i głos trafiają prosto z twojego komputera do komputera
        pomocnika, zaszyfrowane, i nikt ich nie nagrywa. Nasz serwer
        pośredniczący tylko sprawia, że twój komputer dzwoni, i was łączy, za
        pomocą zapieczętowanych wiadomości, których nie może odczytać."
detailsHeading: "Szczegóły"
---

### Kto odpowiada

Cyrano jest tworzony przez Paolo Scanferla pod nazwą floor 0, w Wilnie na
Litwie. Za dane osobowe, które opisuje ta polityka, odpowiada Paolo Scanferla: w
rozumieniu RODO, unijnego prawa o ochronie danych, to Paolo Scanferla decyduje o
celach i sposobach ich przetwarzania. W każdej sprawie dotyczącej twoich danych
albo aby skorzystać ze swoich praw, napisz na adres
[privacy@cyrano.help](mailto:privacy@cyrano.help).

<!-- TO CONFIRM: when floor 0 is registered as a company, in January 2027, name it here as the controller, with its legal form, company code and postal address. -->

### Co nigdy do nas nie trafia

Cyrano nie ma kont, a żaden nasz serwer nie odbiera twoich próśb. To, co
pokazujesz i mówisz, gdy prosisz o pomoc, trafia z twojego komputera do twojego
dostawcy AI, a sesja pomocy zdalnej z twojego komputera do komputera pomocnika:
nic z tego nie przechodzi przez nas. To, co Cyrano pamięta, imiona i zdjęcia
twoich pomocników, klucz twojego dostawcy AI i twoje ustawienia zostają na twoim
komputerze. Tak samo dziennik tego, co robiła aplikacja, który nigdy nie zawiera
tego, co mówisz ani pokazujesz.

### Twój dostawca AI

Gdy prosisz o pomoc, aplikacja wysyła zrzuty ekranu, twój głos, twoje pytania i
to, co pamięta, do wybranego przez ciebie dostawcy AI, OpenAI lub Google, przy
użyciu twojego własnego klucza. To firma wybrana przez ciebie, z którą masz
własną umowę: przetwarza to, co wysyłasz, na swoich warunkach i według swojej
polityki prywatności, nie naszej. Gdy skończysz, aplikacja usuwa rozmowę, którą
przechowuje OpenAI. Gemini nie przechowuje żadnej rozmowy do usunięcia. W
bezpłatnym planie Gemini firma Google może wykorzystywać to, co wysyłasz, do
ulepszania swoich produktów, chyba że mieszkasz w Europejskim Obszarze
Gospodarczym, Szwajcarii lub Wielkiej Brytanii; tam, a także w płatnym planie,
tego nie robi.

### Pomoc zdalna

Aby dodać pomocnika, twój komputer pokazuje kod, który pomocnik wpisuje w
aplikacji internetowej support.cyrano.help. Dzięki temu jego przeglądarka
dostaje klucz, który mają tylko twój i jego komputer. Razem z nim trafiają do
niego twoje imię i, jeśli je wybrano, twoje zdjęcie, które pokazuje mu aplikacja
internetowa; trafiają do niego znowu za każdym razem, gdy odbierasz jego
połączenie.

Dopóki Cyrano działa, pozostaje połączony z naszym serwerem pośredniczącym, raz
dla każdego pomocnika, aby twoi pomocnicy mogli do ciebie dzwonić. Serwer
pośredniczący przekazuje klucz, połączenia i wiadomości, które rozpoczynają
sesję pomocy zdalnej, wszystkie zapieczętowane, więc nie może ich odczytać.
Widzi, że Cyrano działa, ale nie wie, kim jesteś, i nie zapisuje żadnego adresu
IP. To, czego potrzebuje do przekazywania wiadomości, przechowuje przez kilka
godzin, choć jego baza danych może potrzebować jeszcze kilku dni, żeby to
usunąć, a dziennik swoich błędów, bez żadnych wiadomości ani adresów IP, przez
miesiąc.

Podczas sesji pomocy zdalnej twój ekran (główny, jeśli masz kilka), twój głos
oraz głos i wskaźnik pomocnika trafiają prosto między twoim komputerem a jego,
zaszyfrowane, i nikt ich nie nagrywa. Żeby znaleźć do siebie drogę, oba
komputery najpierw pytają publiczne serwery Google i Cloudflare, zwane serwerami
STUN, o swój własny adres w internecie. Te serwery widzą adres IP każdego z
komputerów. Potem oba komputery łączą się bezpośrednio, więc każdy widzi też
adres IP drugiego.

### Dla pomocników

Jeśli pomagasz komuś z Cyrano, aplikacja internetowa support.cyrano.help
przechowuje na twoim urządzeniu tylko imiona osób, którym pomagasz, i ich
zdjęcia, w pamięci twojej przeglądarki, dopóki ich nie usuniesz, oraz to, czy
zamknięto jej wskazówki. Każdy klucz zostaje w twoim menedżerze haseł, jeśli go
tam zapisano. Twoje połączenia i sesje pomocy zdalnej działają tak, jak opisano
wyżej: twój głos i to, co wskazujesz, trafiają prosto do ich komputera,
zaszyfrowane, a twoja przeglądarka pyta te same serwery STUN o swój adres. Imię
i zdjęcie, pod którymi cię dodano, zostają na ich komputerze. Nie zapisujemy
żadnych informacji o odwiedzinach aplikacji internetowej.

### Aktualizacje

Na Macu aplikacja co godzinę sprawdza na naszej stronie, czy jest nowsza wersja.
Na Linuksie zainstalowany pakiet dodaje nasze repozytorium do twojego systemu,
który sprawdza je za każdym razem, gdy szuka aktualizacji. Te sprawdzenia
liczymy jak wizyty na stronie, opisane niżej; sprawdzenie z Maca podaje nam też
wersję aplikacji.

### Ta strona

Strona nie używa plików cookie, śledzenia ani reklam. Dla każdej strony lub
pliku, który z niej pobierasz, łącznie z instalatorami, zapisujemy datę i
godzinę, stronę, stronę, która do niej prowadziła, to, co twoja przeglądarka
mówi o sobie (na przykład swoją nazwę i twój system operacyjny), oraz twój kraj,
ale nigdy twój adres IP. Używamy ich tylko do liczenia odwiedzin i pobrań i
przechowujemy je przez rok. Jeśli zamkniesz propozycję innego języka na stronie,
twoja przeglądarka to zapamięta; ta informacja nigdy nie opuszcza twojej
przeglądarki.

### Lista oczekujących na Windowsa

Jeśli zostawisz swój adres e-mail, żeby dowiedzieć się, kiedy Cyrano będzie
działać na Windowsie, zachowamy go, razem z językiem strony, wyłącznie po to, by
napisać do ciebie raz, gdy tak się stanie, a potem go usuniemy. Każdego ranka
adresy z danego dnia trafiają do nas e-mailem i są usuwane z serwera; zostają w
naszej skrzynce, dopóki do ciebie nie napiszemy. To, czy go zostawisz, zależy od
ciebie, i w każdej chwili możesz poprosić nas o jego usunięcie.

### E-maile, które do nas piszesz

Jeśli do nas napiszesz, zachowamy twoją wiadomość, żeby odpowiedzieć i załatwić
twoją sprawę.

<!-- TO CONFIRM: how long emails to us, and the waiting list's emails, are kept, and who hosts the mailbox that receives them, to name under "Who else handles it". -->

### Dlaczego je mamy i jak długo

- **Statystyki odwiedzin i pobrań oraz sprawdzenia aktualizacji**: żeby widzieć,
  jak używane są strona i aplikacja oraz które wersje wciąż działają. Prawo na
  to pozwala w ramach naszego prawnie uzasadnionego interesu, bo nic z tego nie
  mówi nam, kim jesteś. Przechowywane przez rok.
- **Połączenie z serwerem pośredniczącym**: żeby twoi pomocnicy mogli do ciebie
  dzwonić, czyli usługa, o którą poproszono, dodając ich. Przechowywane przez
  kilka godzin.
- **Twój adres e-mail na liście oczekujących**: bo prosisz nas, żebyśmy do
  ciebie napisali, czyli za twoją zgodą. Przechowywany, dopóki do ciebie nie
  napiszemy.
- **E-maile, które do nas piszesz**: żeby ci odpowiedzieć, w ramach naszego
  prawnie uzasadnionego interesu, albo dlatego, że wymaga tego prawo, gdy
  korzystasz ze swoich praw.

<!-- TO CONFIRM: the legal basis chosen for each: legitimate interest for the counts and update checks, the performance of a contract for the relay server's connection, consent for the waiting list, and legitimate interest or a legal obligation for emails. -->

Nigdy nie sprzedajemy twoich danych, nie wykorzystujemy ich do reklam i nie
podejmujemy wobec ciebie żadnych zautomatyzowanych decyzji.

### Kto jeszcze je przetwarza

Amazon Web Services (AWS) obsługuje dla nas stronę, serwer pośredniczący i listę
oczekujących w swoich centrach danych w Sztokholmie w Szwecji, w Unii
Europejskiej. Jego sieć odpowiada na każdą wizytę na stronie i w aplikacji
internetowej dla pomocników z miejsca najbliższego tobie, które może się
znajdować poza Unią Europejską. AWS przetwarza twoje dane wyłącznie na nasze
polecenie.

<!-- TO CONFIRM: the AWS company that the data processing agreement is with, and the safeguards, such as the standard contractual clauses, for what CloudFront handles outside the European Union. -->

### Twoje prawa

Możesz poprosić nas, żebyśmy pokazali ci dane, które o tobie mamy, poprawili je,
usunęli, ograniczyli to, co z nimi robimy, przestali ich używać albo przekazali
ci je w formie, którą możesz zabrać gdzie indziej. Jeśli mamy je za twoją zgodą,
możesz ją w każdej chwili wycofać. Napisz na adres
[privacy@cyrano.help](mailto:privacy@cyrano.help): odpowiadamy w ciągu miesiąca.
Statystyki odwiedzin nie zawierają niczego, co mówiłoby nam, które z nich są
twoje, więc nie możemy znaleźć twoich, żeby je pokazać lub usunąć.

Jeśli uważasz, że niewłaściwie przetwarzaliśmy twoje dane, możesz złożyć skargę
do litewskiego Państwowego Inspektoratu Ochrony Danych (Valstybinė duomenų
apsaugos inspekcija, VDAI) na stronie [vdai.lrv.lt](https://vdai.lrv.lt) albo do
organu ochrony danych kraju UE, w którym mieszkasz.

### Zmiany tej polityki

Gdy zmieniamy tę politykę, zmieniamy ją na tej stronie, z datą na górze.

<!-- TO CONFIRM: whether changes are announced in any other way, such as an email to the waiting list. -->
