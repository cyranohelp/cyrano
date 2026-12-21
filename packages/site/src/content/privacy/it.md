---
title: "Informativa sulla privacy"
description:
  "Dove vanno il tuo schermo, la tua voce e i tuoi dati quando usi Cyrano, in
  breve e nel dettaglio."
updated: "Dicembre 2026"
heading: "La tua privacy"
aiSupport:
  heading: "Quando chiedi aiuto a Cyrano"
  diagram:
    computer: "Il tuo computer"
    aiProvider: "Il tuo provider di IA"
    aiProviders: "OpenAI o Google Gemini"
    toAiProvider:
      screenshots: "Screenshot"
      voice: "Voce"
      memory: "Memoria"
      accessibleName:
        "Dal tuo computer al tuo provider di IA: screenshot, voce e memoria"
    facts:
      when: "Solo mentre chiedi aiuto."
      where: "Nulla arriva a noi."
  questions:
    - question: "Cyrano guarda il mio schermo?"
      answer:
        "Solo mentre gli chiedi aiuto. Guarda il tuo schermo per trovare il
        passo successivo, e smette quando hai finito. Il resto del tempo, a meno
        che tu non risponda alla chiamata di un aiutante, non guarda e non
        ascolta."
    - question: "Chi vede quello che mostro e dico?"
      answer:
        "Solo il provider di IA che hai scelto, OpenAI o Google Gemini, con la
        tua chiave. Va direttamente dal tuo computer a lui, e non arriva mai a
        noi."
    - question: "Il provider di IA lo conserva?"
      answer:
        "Quando hai finito, Cyrano cancella la conversazione da OpenAI. Gemini
        non conserva nessuna conversazione da cancellare, ma con il piano
        gratuito di Gemini, Google può, a seconda di dove vivi, usare ciò che
        invii per migliorare i suoi prodotti; con un piano a pagamento, no.
        Qualsiasi altra cosa conservino dalla loro parte, come i log, dipende
        dai loro termini."
    - question: "Cosa ricorda Cyrano?"
      answer:
        "Cosa hai chiesto e com'è andata, per 7 giorni, così da capirti meglio
        la volta dopo. Questa memoria resta sul tuo computer e va al provider di
        IA solo quando chiedi di nuovo aiuto. Nelle impostazioni puoi cambiare
        quanto dura, disattivarla o far dimenticare tutto a Cyrano."
    - question: "Cyrano può cliccare o scrivere al posto mio?"
      answer: "No. Ti mostra dove cliccare, e lo fai tu."
remoteSupport:
  heading: "Quando un aiutante ti chiama"
  diagram:
    relayServer: "Il nostro server di inoltro"
    relayServerRole: "Collega la chiamata, *non può* leggere i messaggi"
    helperCall:
      label: "Chiama"
      accessibleName:
        "Dal tuo aiutante al nostro server di inoltro: la chiamata"
    ring:
      label: "Squilla"
      accessibleName:
        "Dal nostro server di inoltro al tuo computer: la chiamata squilla"
    screenAndVoice:
      screen: "Il tuo schermo"
      conjunction: "e"
      voice: "la tua voce"
      accessibleName:
        "Dal tuo computer al tuo aiutante: il tuo schermo e la tua voce, cifrati"
    voiceAndPointer:
      voice: "La sua voce"
      conjunction: "e"
      pointer: "il suo puntatore"
      accessibleName:
        "Dal tuo aiutante al tuo computer: la sua voce e il suo puntatore,
        cifrati"
    computer: "Il tuo computer"
    helper: "Il tuo aiutante"
    facts:
      when: "Solo dopo che rispondi"
      how: "Cifrato"
      where: "Mai attraverso il nostro server"
  questions:
    - question: "Chi può chiamarmi?"
      answer:
        "Solo le persone che hai aggiunto come aiutanti: ognuna ha digitato un
        codice che il tuo computer ti ha mostrato. Nessun altro può chiamarti,
        nemmeno noi."
    - question: "Un aiutante può vedere il mio schermo a mia insaputa?"
      answer:
        "No. La sua chiamata squilla, e non viene condiviso nulla finché non
        rispondi. Allora vede il tuo schermo e ti sente, e può indicare le cose,
        ma non può cliccare né scrivere. Puoi riagganciare in qualsiasi momento."
    - question: "La chiamata passa dai vostri server?"
      answer:
        "No. Il tuo schermo e la tua voce vanno direttamente dal tuo computer a
        quello del tuo aiutante, cifrati, e nessuno li registra. Il nostro
        server di inoltro fa solo squillare la chiamata e vi mette in contatto,
        con messaggi sigillati che non può leggere."
detailsHeading: "I dettagli"
---

### Chi è responsabile

Cyrano è sviluppato da Paolo Scanferla, con il nome floor 0, a Vilnius, in
Lituania. Nelle parole del GDPR, la legge dell'Unione europea sulla protezione
dei dati, la titolarità del trattamento dei dati personali descritti da questa
informativa spetta a Paolo Scanferla. Per qualsiasi domanda sui tuoi dati, o per
esercitare i tuoi diritti, scrivi a
[privacy@cyrano.help](mailto:privacy@cyrano.help).

<!-- TO CONFIRM: when floor 0 is registered as a company, in January 2027, name it here as the controller, with its legal form, company code and postal address. -->

### Ciò che non arriva mai a noi

Cyrano non ha account, e nessun nostro server riceve le tue richieste. Ciò che
mostri e dici quando chiedi aiuto va dal tuo computer al tuo provider di IA, e
una sessione di supporto remoto va dal tuo computer a quello del tuo aiutante:
niente di tutto questo passa da noi. Ciò che Cyrano ricorda, i nomi e le foto
dei tuoi aiutanti, la chiave del tuo provider di IA e le tue impostazioni
restano sul tuo computer. Così anche il registro di ciò che l'app ha fatto, che
non contiene mai ciò che hai detto o mostrato.

### Il tuo provider di IA

Quando chiedi aiuto, l'app invia i tuoi screenshot, la tua voce, le tue domande
e ciò che ricorda al provider di IA che hai scelto, OpenAI o Google, con la tua
chiave. È un'azienda che hai scelto tu e con cui hai un tuo accordo: tratta ciò
che invii secondo i suoi termini e la sua informativa sulla privacy, non i
nostri. Quando hai finito, l'app cancella la conversazione che OpenAI conserva.
Gemini non conserva nessuna conversazione da cancellare. Con il piano gratuito
di Gemini, Google può usare ciò che invii per migliorare i suoi prodotti, a meno
che tu non viva nello Spazio economico europeo, in Svizzera o nel Regno Unito;
lì, e con un piano a pagamento, non lo fa.

### Supporto remoto

Per aggiungere un aiutante, il tuo computer mostra un codice che l'aiutante
digita nell'app web support.cyrano.help. Così il suo browser riceve una chiave
che hanno solo il tuo computer e il suo. Insieme vanno il tuo nome e, se ne hai
scelta una, la tua foto, che l'app web gli mostra; vanno di nuovo ogni volta che
rispondi alla sua chiamata.

Mentre Cyrano è in funzione, resta collegato al nostro server di inoltro, una
volta per ogni aiutante, perché i tuoi aiutanti possano chiamarti. Il server di
inoltro inoltra la chiave, le chiamate e i messaggi che avviano una sessione di
supporto remoto, tutti sigillati, così che non può leggerli. Può sapere che
Cyrano è in funzione, ma non chi sei, e non registra nessun indirizzo IP.
Conserva ciò che gli serve per inoltrare i messaggi per qualche ora, anche se il
suo database può metterci qualche giorno in più a cancellarlo, e un registro dei
suoi errori, senza alcun messaggio né indirizzo IP, per un mese.

Durante una sessione di supporto remoto, il tuo schermo (quello principale, se
ne hai più di uno), la tua voce, e la voce e il puntatore del tuo aiutante vanno
direttamente tra il tuo computer e il suo, cifrati, e nessuno li registra. Per
trovare la strada l'uno verso l'altro, i due computer chiedono prima a server
pubblici di Google e Cloudflare, detti server STUN, il proprio indirizzo su
internet. Questi server vedono l'indirizzo IP di ciascun computer. Poi i due
computer si collegano direttamente, quindi ciascuno vede anche l'indirizzo IP
dell'altro.

### Per gli aiutanti

Se aiuti qualcuno con Cyrano, l'app web support.cyrano.help conserva sul tuo
dispositivo solo i nomi delle persone che aiuti e le loro foto, nello spazio di
archiviazione del browser finché non li rimuovi, e se hai chiuso i suoi
suggerimenti. Ogni chiave resta nel tuo gestore di password, se ce l'hai
salvata. Le tue chiamate e le sessioni di supporto remoto funzionano come
descritto sopra: la tua voce e ciò che indichi vanno direttamente al loro
computer, cifrati, e il tuo browser chiede il proprio indirizzo agli stessi
server STUN. Il nome e la foto con cui ti hanno aggiunto restano sul loro
computer. Non teniamo traccia delle visite all'app web.

### Aggiornamenti

Su un Mac, l'app controlla il nostro sito una volta all'ora per cercare una
versione più recente. Su Linux, il pacchetto che hai installato aggiunge il
nostro repository al tuo sistema, che lo controlla ogni volta che cerca
aggiornamenti. Contiamo questi controlli come visite al sito, più sotto; il
controllo di un Mac ci dice anche la versione dell'app.

### Questo sito

Il sito non usa cookie, né tracciamento, né pubblicità. Per ogni pagina o file
che ne ottieni, download compresi, conserviamo la data e l'ora, la pagina, la
pagina che vi ha portato, ciò che il tuo browser dice di sé (come il suo nome e
il tuo sistema operativo) e il tuo Paese, ma mai il tuo indirizzo IP. Li usiamo
solo per contare visite e download, e li conserviamo per un anno. Se chiudi il
suggerimento del sito di un'altra lingua, il tuo browser lo ricorda; questo non
lascia mai il tuo browser.

### La lista d'attesa per Windows

Se lasci la tua email per sapere quando Cyrano funzionerà su Windows, la
conserviamo, con la lingua della pagina, solo per scriverti una volta, quando
succederà, e poi la cancelliamo. Ogni mattina gli indirizzi del giorno ci
arrivano per email e vengono cancellati dal server; restano nella nostra casella
finché non ti abbiamo scritto. Lasciarla dipende da te, e puoi chiederci di
cancellarla in qualsiasi momento.

### Le email che ci scrivi

Se ci scrivi, conserviamo la tua email per un anno per risponderti e per gestire
ciò che ci chiedi, e poi la cancelliamo.

### Perché li abbiamo, e per quanto tempo

- **Conteggi di visite e download, e controlli degli aggiornamenti**: per vedere
  come vengono usati il sito e l'app, e quali versioni sono ancora in uso. La
  legge lo consente come nostro legittimo interesse, dato che nulla di tutto
  questo ci dice chi sei. Conservati un anno.
- **Il collegamento al server di inoltro**: perché i tuoi aiutanti possano
  chiamarti, il servizio che hai chiesto aggiungendoli. Conservato qualche ora.
- **La tua email nella lista d'attesa**: perché ci hai chiesto di scriverti,
  cioè con il tuo consenso. Conservata finché non ti abbiamo scritto.
- **Le email che ci scrivi**: per risponderti, come nostro legittimo interesse,
  o perché la legge lo richiede quando eserciti i tuoi diritti. Conservate un
  anno.

Non vendiamo mai i tuoi dati, non li usiamo per la pubblicità e non prendiamo
decisioni automatizzate su di te.

### Chi altro li tratta

Amazon Web Services (AWS) gestisce per noi il sito, il server di inoltro e la
lista d'attesa, nei suoi data center di Stoccolma, in Svezia, nell'Unione
europea. La sua rete risponde a ogni visita al sito e all'app web degli aiutanti
dal punto più vicino a te, che può trovarsi fuori dall'Unione europea. AWS
tratta i tuoi dati solo secondo le nostre istruzioni.

<!-- TO CONFIRM: the AWS company that the data processing agreement is with, and the safeguards, such as the standard contractual clauses, for what CloudFront handles outside the European Union. -->

La nostra casella di posta, che riceve le email che ci scrivi e gli indirizzi
della lista d'attesa, è ospitata da FounderMail, un servizio di posta
elettronica della società italiana Webco S.r.l.s. Conserva le email negli Stati
Uniti, nei data center di Microsoft, con le garanzie che il diritto dell'UE
richiede per questo: il quadro UE-USA per la protezione dei dati personali e le
clausole contrattuali tipo della Commissione europea. Le tratta solo secondo le
nostre istruzioni.

### I tuoi diritti

Puoi chiederci di mostrarti i dati che abbiamo su di te, di correggerli, di
cancellarli, di limitare ciò che ne facciamo, di smettere di usarli o di darteli
in un formato che puoi portare altrove. Quando li abbiamo con il tuo consenso,
puoi revocarlo in qualsiasi momento. Scrivi a
[privacy@cyrano.help](mailto:privacy@cyrano.help): rispondiamo entro un mese. I
conteggi delle visite non contengono nulla che ci dica quali sono i tuoi, quindi
non possiamo trovare i tuoi per mostrarteli o cancellarli.

Se pensi che abbiamo trattato male i tuoi dati, puoi presentare un reclamo
all'Ispettorato statale per la protezione dei dati della Lituania (Valstybinė
duomenų apsaugos inspekcija, VDAI), su [vdai.lrv.lt](https://vdai.lrv.lt), o
all'autorità per la protezione dei dati del Paese dell'UE in cui vivi.

### Modifiche a questa informativa

Quando modifichiamo questa informativa, la modifichiamo su questa pagina, con la
data in alto.
