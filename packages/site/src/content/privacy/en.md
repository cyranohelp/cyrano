---
title: "Privacy policy"
description:
  "Where your screen, your voice and your data go when you use Cyrano, in short
  and in detail."
updated: "December 2026"
heading: "Your privacy"
aiSupport:
  heading: "When you ask Cyrano for help"
  diagram:
    computer: "Your computer"
    aiProvider: "Your AI provider"
    aiProviders: "OpenAI or Google Gemini"
    toAiProvider:
      screenshots: "Screenshots"
      voice: "Voice"
      memory: "Memory"
      accessibleName:
        "From your computer to your AI provider: screenshots, voice and memory"
    facts:
      when: "Only while you ask for help."
      where: "Nothing reaches us."
  questions:
    - question: "Does Cyrano watch my screen?"
      answer:
        "Only while you ask it for help. It looks at your screen to find the
        next step, and stops when you're done. The rest of the time, unless you
        answer a helper's call, it doesn't look and doesn't listen."
    - question: "Who sees what I show and say?"
      answer:
        "Only the AI provider you chose, OpenAI or Google Gemini, with your own
        key. It goes straight from your computer to them, and never reaches us."
    - question: "Does the AI provider keep it?"
      answer:
        "When you're done, Cyrano deletes the conversation from OpenAI. Gemini
        keeps no conversation to delete, but on Gemini's free tier, Google may,
        depending on where you live, use what you send to improve its products;
        on a paid tier, it doesn't. Anything else they keep on their side, such
        as logs, is up to their own terms."
    - question: "What does Cyrano remember?"
      answer:
        "What you asked and how it went, for 7 days, so that it understands you
        better next time. This memory stays on your computer and goes to the AI
        provider only when you ask for help again. In the settings you can
        change how long it lasts, turn it off, or make Cyrano forget everything."
    - question: "Can Cyrano click or type for me?"
      answer: "No. It shows you where to click, and you do it."
remoteSupport:
  heading: "When a helper calls you"
  diagram:
    relayServer: "Our relay server"
    relayServerRole: "Connects the call, *cannot* read the messages"
    helperCall:
      label: "Calls"
      accessibleName: "From your helper to our relay server: the call"
    ring:
      label: "Rings"
      accessibleName: "From our relay server to your computer: the call rings"
    screenAndVoice:
      screen: "Your screen"
      conjunction: "and"
      voice: "your voice"
      accessibleName:
        "From your computer to your helper: your screen and your voice,
        encrypted"
    voiceAndPointer:
      voice: "Their voice"
      conjunction: "and"
      pointer: "their pointer"
      accessibleName:
        "From your helper to your computer: their voice and their pointer,
        encrypted"
    computer: "Your computer"
    helper: "Your helper"
    facts:
      when: "Only after you answer"
      how: "Encrypted"
      where: "Never through our server"
  questions:
    - question: "Who can call me?"
      answer:
        "Only the people you added as helpers: each typed in a code that your
        computer showed you. Nobody else can call you, not even us."
    - question: "Can a helper see my screen without me knowing?"
      answer:
        "No. Their call rings, and nothing is shared until you answer. Then they
        see your screen and hear you, and they can point at things, but they
        can't click or type. You can hang up at any time."
    - question: "Does the call go through your servers?"
      answer:
        "No. Your screen and voice go straight from your computer to your
        helper's, encrypted, and nobody records them. Our relay server only
        rings the call and connects you, with sealed messages it can't read."
detailsHeading: "The details"
---

### Who is responsible

Cyrano is made by Paolo Scanferla, working as floor 0, in Vilnius, Lithuania,
who is responsible for the personal data that this policy describes: in the
words of the GDPR, the European Union's data protection law, the controller. For
any question about your data, or to use your rights, write to
[privacy@cyrano.help](mailto:privacy@cyrano.help).

<!-- TO CONFIRM: when floor 0 is registered as a company, in January 2027, name it here as the controller, with its legal form, company code and postal address. -->

### What never reaches us

Cyrano has no accounts, and no server of ours receives your requests. What you
show and say when you ask for help goes from your computer to your AI provider,
and a remote support session goes from your computer to your helper's: neither
passes through us. What Cyrano remembers, the names and photos of your helpers,
your AI provider's key and your settings stay on your computer. So does the
app's log of what it did, which never holds what you said or showed.

### Your AI provider

When you ask for help, the app sends your screenshots, your voice, your
questions and what it remembers to the AI provider you chose, OpenAI or Google,
with your own key. It's a company you chose and have your own agreement with: it
handles what you send under its own terms and privacy policy, not ours. When
you're done, the app deletes the conversation that OpenAI keeps. Gemini keeps no
conversation to delete. On Gemini's free tier, Google may use what you send to
improve its products, unless you live in the European Economic Area, Switzerland
or the United Kingdom; there, and on a paid tier, it doesn't.

### Remote support

To add a helper, your computer shows a code that they type into the support app,
at support.cyrano.help. This gives their browser a key that only your computer
and theirs have. With it go your name and, if you chose one, your photo, which
the support app shows them; they go again whenever you answer their call.

While Cyrano runs, it stays connected to our relay server, once for each helper,
so that your helpers can call you. The relay server passes on the key, the calls
and the messages that start a remote support session, all sealed, so that it
can't read them. It can tell that Cyrano is running, but not who you are, and it
records no IP address. It keeps what it needs to pass messages on for a few
hours, though its database may take a few days more to clear it, and a log of
its errors, without any message or IP address, for a month.

During a remote support session, your screen (the main one, if you have
several), your voice, and your helper's voice and pointer go straight between
your computer and theirs, encrypted, and nobody records them. To find a way to
each other, both computers first ask public servers of Google and Cloudflare,
called STUN servers, for their own address on the internet. These servers see
each computer's IP address. The two computers then connect directly, so each
also sees the other's IP address.

### For helpers

If you help someone with Cyrano, the support app keeps on your device only the
names of the people you help and their photos, in your browser's storage until
you remove them, and whether you closed its hints. Each key stays in your
password manager, if you saved it there. Your calls and remote support sessions
work as described above: your voice and what you point at go straight to their
computer, encrypted, and your browser asks the same STUN servers for its
address. The name and photo under which they added you stay on their computer.
We keep no record of visits to the support app.

### Updates

On a Mac, the app checks our website for a newer version once an hour. On Linux,
the package you installed adds our repository to your system, which checks it
whenever it looks for updates. We count these checks like visits to the website,
below; a Mac's check also tells us the app's version.

### This website

The website uses no cookies, no tracking and no ads. For each page or file that
you get from it, downloads included, we keep the date and time, the page, the
page that linked to it, what your browser says about itself (such as its name
and your operating system) and your country, but never your IP address. We use
them only to count visits and downloads, and keep them for a year. If you close
the website's suggestion of another language, your browser remembers it; that
never leaves your browser.

### The Windows waiting list

If you leave your email to hear when Cyrano runs on Windows, we keep it, with
the language of the page, only to write to you once, when it does, and then
delete it. Each morning, the day's addresses are emailed to us and deleted from
the server; they stay in our mailbox until we've written to you. Leaving it is
up to you, and you can ask us to delete it at any time.

### Emails you write to us

If you write to us, we keep your email to answer it and to handle what you ask.

<!-- TO CONFIRM: how long emails to us, and the waiting list's emails, are kept, and who hosts the mailbox that receives them, to name under "Who else handles it". -->

### Why we hold it, and for how long

- **Visit and download counts, and update checks**: to see how the website and
  the app are used, and which versions still run. The law allows it as our
  legitimate interest, since none of it tells us who you are. Kept a year.
- **The relay server's connection**: so that your helpers can call you, the
  service you asked for when you added them. Kept a few hours.
- **Your waiting-list email**: because you asked us to write to you, which is
  your consent. Kept until we've written to you.
- **Emails you write to us**: to answer you, as our legitimate interest, or
  because the law requires it when you use your rights.

<!-- TO CONFIRM: the legal basis chosen for each: legitimate interest for the counts and update checks, the performance of a contract for the relay server's connection, consent for the waiting list, and legitimate interest or a legal obligation for emails. -->

We never sell your data or use it for advertising, and we make no automatic
decisions about you.

### Who else handles it

Amazon Web Services (AWS) runs our website, relay server and waiting list for
us, in its data centres in Stockholm, Sweden, in the European Union. Its network
answers each visit to the website and to the support app from the place nearest
to you, which may be outside the European Union. AWS handles your data only on
our instructions.

<!-- TO CONFIRM: the AWS company that the data processing agreement is with, and the safeguards, such as the standard contractual clauses, for what CloudFront handles outside the European Union. -->

### Your rights

You can ask us to show you the data we hold about you, to correct it, to delete
it, to limit what we do with it, to stop using it, or to give it to you in a
form that you can take elsewhere. Where we hold it with your consent, you can
withdraw it at any time. Write to
[privacy@cyrano.help](mailto:privacy@cyrano.help): we answer within a month. The
visit counts hold nothing that tells us which of them are yours, so we can't
find yours to show or delete them.

If you think we've handled your data wrongly, you can complain to Lithuania's
State Data Protection Inspectorate (VDAI), at
[vdai.lrv.lt](https://vdai.lrv.lt), or to the data protection authority of the
EU country where you live.

### Changes to this policy

When we change this policy, we change it on this page, with the date at the top.

<!-- TO CONFIRM: whether changes are announced in any other way, such as an email to the waiting list. -->
