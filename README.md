<p align="center">
  <a href="https://cyrano.help">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/marketing/readme-hero.png">
      <source media="(prefers-color-scheme: light)" srcset="assets/marketing/readme-hero-light.png">
      <img src="assets/marketing/readme-hero.png" alt="Cyrano: Dead-simple tech support. An AI-powered on-screen guide that helps your parents solve computer problems on their own." width="838">
    </picture>
  </a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/marketing/how-it-works.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/marketing/how-it-works-light.png">
    <img src="assets/marketing/how-it-works.png" alt="How it works: 1. They hold F12. 2. They ask in their own words, such as “How do I attach a photo to this email?”. 3. Cyrano points at what to click next, such as the Attach button." width="838">
  </picture>
</p>

### Demos

#### Guide step-by-step

Cyrano breaks a task into one click at a time, points at each button, and reads
the step aloud. It only ever points, so they stay in control of every click.

https://github.com/user-attachments/assets/f3c5fa7c-2e00-466b-a4cb-d22cb72990b3

#### Spot a scam

It also flags likely scams and explains error messages in plain words.

https://github.com/user-attachments/assets/60fb74c1-a2ee-4253-a0ad-904c18aa4b7f

#### Live support

When they still need a human, a trusted helper can connect from any browser at
[support.cyrano.help](https://support.cyrano.help) to see the screen, talk, and
point, end-to-end encrypted.

https://github.com/user-attachments/assets/eb735252-4914-48e5-9360-ab777f7ec638

### Other features

- **Live support:** Connect from any browser at
  [support.cyrano.help](https://support.cyrano.help), with end-to-end
  encryption.
- **No account required:** Bring your own AI provider (OpenAI or Google Gemini),
  so you control who sees what.
- **Speaks their language:** Available in English, Italian, Lithuanian, Spanish,
  French, German, Portuguese, and Polish.

## Install

- **macOS:** Download [`Cyrano.dmg`](https://cyrano.help/downloads/Cyrano.dmg)
  and drag Cyrano to `/Applications`.
- **Linux:** Download
  [`cyrano_amd64.deb`](https://cyrano.help/downloads/cyrano_amd64.deb) (Ubuntu
  24.04+, XFCE on X11 or GNOME 50+ on Wayland) and run
  `sudo apt install ./cyrano_amd64.deb`.
- **Windows:** Coming soon. Join the waiting list on
  [cyrano.help](https://cyrano.help).

On first start, Cyrano opens a short setup wizard.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/marketing/setup-wizard.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/marketing/setup-wizard-light.png">
    <img src="assets/marketing/setup-wizard.png" alt="Cyrano setup wizard steps: 1. AI provider (choose OpenAI or Google Gemini and paste your API key), 2. Permissions (grant Microphone and Screen permissions on macOS or Wayland), 3. Basic settings (adjust language, voice, and shortcut)." width="838">
  </picture>
</p>

## Updates

On macOS, Cyrano updates itself through [Sparkle](https://sparkle-project.org):
it checks for a new release every hour and installs it while it is idle. It does
so by default because you install it for someone who would not update it by
themselves, and you want it kept up to date without anyone having to act: an
outdated app is the bigger risk for them. To be asked first, choose "Asks first"
under "Updates" in the setup wizard or the settings window. Sparkle installs
only an update signed with Cyrano's update key or its Apple Developer ID, and
both the app and its disk image are notarized by Apple.

On Linux, the `.deb` adds Cyrano's apt repository, signed with its own key, so
new releases come with the system's updates.

## Security

See [`SECURITY.md`](SECURITY.md) for how to report a vulnerability privately.

## License

Cyrano is free software, under the GNU Affero General Public License, version 3
only: see [`LICENSE`](LICENSE).

The license covers the code only. It grants no right to the name "Cyrano", its
logo or its mascot: a modified version that you distribute must have a name and
a look of its own.
