<div align="center">

<p>
  <img src="app/src-tauri/icons/icon.png" alt="tabear, free open source browser picker for Windows and macOS" width="96" height="96"/>
</p>

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="resources/assets/brand/wordmark-dark.svg"/>
    <img src="resources/assets/brand/wordmark-light.svg" alt="Tabear" height="64"/>
  </picture>
</p>

# Tabear — Free Open Source Browser Picker for Windows and macOS

**Choose which browser opens every link. Rules per site, per app and per browser profile, and a small picker beside your cursor for everything else.**

**No accounts. No subscriptions. No telemetry. Everything stays on your computer.**

<p>
  <a href="https://github.com/rgdevment/LinkUnbound/releases">
    <img src="https://img.shields.io/github/v/release/rgdevment/LinkUnbound?include_prereleases&style=flat-square&label=Latest&color=0078D4" alt="Latest Release"/>
  </a>
  <img src="https://img.shields.io/badge/Platform-Windows-0078D4?style=flat-square" alt="Platform: Windows"/>
  <img src="https://img.shields.io/badge/Platform-macOS-000000?style=flat-square&logo=apple" alt="Platform: macOS"/>
  <a href="#license">
    <img src="https://img.shields.io/github/license/rgdevment/LinkUnbound?style=flat-square&color=lightgrey" alt="License GPL-3.0"/>
  </a>
  <a href="https://github.com/sponsors/rgdevment">
    <img src="https://img.shields.io/badge/GitHub-Sponsor-EA4AAA?style=flat-square&logo=githubsponsors&logoColor=white" alt="Sponsor on GitHub"/>
  </a>
  <a href="https://buymeacoffee.com/rgdevment">
    <img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-☕-FFDD00?style=flat-square&logo=buy-me-a-coffee&logoColor=black" alt="Buy Me a Coffee"/>
  </a>
</p>

<p>
  <img src="resources/assets/store/screenshots/en/01-picker.png" alt="tabear browser picker: you choose which browser opens every link. A GitHub link clicked in Slack opens a picker beside the cursor listing Google Chrome, Mozilla Firefox and Vivaldi with their profiles" width="92%"/>
</p>

<h4>Download tabear</h4>

<p align="center">
  <a href="https://apps.microsoft.com/detail/9N9F7C8Q43KC">
    <img src="https://img.shields.io/badge/Windows-Microsoft_Store-0078D4?style=for-the-badge&logo=microsoft" alt="Get tabear browser picker from Microsoft Store"/>
  </a>
  &nbsp;
  <a href="#installation">
    <img src="https://img.shields.io/badge/Windows-winget-0078D4?style=for-the-badge&logo=windows" alt="Install tabear browser picker with winget on Windows"/>
  </a>
  &nbsp;
  <a href="#getting-started">
    <img src="https://img.shields.io/badge/macOS-Homebrew-FBB040?style=for-the-badge&logo=homebrew&logoColor=black" alt="Install tabear browser picker via Homebrew on macOS"/>
  </a>
</p>

<p align="center">
  <sub>Prefer a direct download? <a href="https://github.com/rgdevment/LinkUnbound/releases/latest">GitHub Releases</a> has standalone installers — Windows (.exe) · macOS (.dmg, one per chip)</sub>
</p>

<p align="center">
  <sub>Site and docs: <a href="https://www.tabear.app"><b>www.tabear.app</b></a> · <a href="https://github.com/rgdevment/LinkUnbound/wiki">Wiki</a></sub>
</p>

</div>

---

**tabear** (formerly LinkUnbound) is a free, open source **browser picker** for Windows and macOS — a small tool that makes itself the default browser and then asks *you* which real browser should open each link. Click a link in Teams, Outlook, Slack, Discord, a PDF, a terminal, anywhere: if you have a rule for it, the right browser opens at once; if not, a little **browser chooser** pops up next to your cursor and you pick with a click or a key.

It is the missing piece for anyone who lives with more than one browser: work in one, personal life in another, a client's tools in a third profile. Instead of changing the system default every week, you set a **rule per site, per subdomain, per exact address or per app** — "everything from Slack in Brave", "docs.google.com in the work profile of Chrome" — and the rest goes through the picker.

**Why people choose tabear over other browser pickers:**

- **Windows and macOS, one app** — the same rules, the same picker and the same settings on both systems
- **Rules by the app a link came from** — not only by its address: everything Teams sends can open in your work browser
- **Browser profiles, found on their own** — every Chromium profile becomes its own choice, with private windows for every browser
- **Truly free** — no premium tier, no trial, no feature held back. GPL-3.0
- **Private by design** — no account, no telemetry, no cloud. Your rules are a small JSON file on your own disk
- **Signed automatic updates** — or through the Microsoft Store and Homebrew, if that is where you got it

---

## Table of Contents

- [Why I Built This](#why-i-built-this)
- [Who Is This For?](#who-is-this-for)
- [Getting Started](#getting-started)
- [What It Does](#what-it-does)
- [Privacy and Security](#privacy-and-security)
- [How It Works](#how-it-works)
- [FAQ](#faq)
- [Alternatives](#alternatives)
- [Localization](#localization)
- [Other Tools by the Same Author](#other-tools-by-the-same-author)
- [Support the Project](#support-the-project)
- [Want to Help?](#want-to-help)
- [License](#license)

---

## Why I Built This

There is no company behind this. I am one developer who got tired of the operating system deciding which browser opens a link. Work lived in one browser, personal life in another, and every link clicked in a chat or an email landed in whichever one the system had been told was the default.

So I built the browser selector I wanted, for myself, and put it out for whoever has the same itch. That shapes everything about it: **no ads, no telemetry, no analytics, no accounts, no subscriptions, no cloud, no data collection** — the only thing it ever asks the network is whether a new version exists, and you can turn that off. Your rules live in a small JSON file on your own disk, and you can read every line of the code that touches them.

---

## Who Is This For?

Anyone who keeps **more than one browser or more than one browser profile** and wants every link to land in the right one without thinking about it:

- People who keep **work and personal browsing apart**, with a browser or a Chrome profile for each
- Developers who test in several browsers and keep their daily one clean
- Consultants and freelancers with **a browser profile per client**
- Anyone whose links arrive from **Teams, Outlook, Slack or Discord** and should not all open in the same place

If you only ever use one browser, tabear has nothing to choose between, and that is a fair reason to walk away.

---

## Getting Started

<p align="center">
  <img src="resources/assets/store/screenshots/en/07-closing.png" alt="tabear, free and open source browser picker for Windows and macOS, available from the Microsoft Store, Homebrew and GitHub Releases" width="92%"/>
</p>

### Requirements

- Windows 10 or 11, **or** macOS 13 (Ventura) or newer
- At least two browsers installed

### Installation

**Windows — Microsoft Store** (recommended): [Get it from Microsoft Store](https://apps.microsoft.com/detail/9N9F7C8Q43KC) — one click, auto-updates, no security warnings.

**Windows — winget**: the Windows Package Manager takes the same installer from GitHub Releases and checks it against the hash in its catalogue:

```powershell
winget install rgdevment.LinkUnbound
```

The package id keeps the old name, `rgdevment.LinkUnbound`, because winget cannot rename an id; the package itself shows up as tabear. tabear keeps itself up to date from then on, so `winget upgrade --all` leaves it alone; `winget upgrade rgdevment.LinkUnbound` still works when you name it.

**Windows — standalone installer**: download from [GitHub Releases](https://github.com/rgdevment/LinkUnbound/releases/latest).

**macOS** — install via Homebrew (signed and notarized):

```bash
brew tap rgdevment/tap
brew trust rgdevment/tap
brew install --cask tabear          # stable
brew install --cask tabear-beta     # pre-release, while one is out
```

Or download the `.dmg` directly from [GitHub Releases](https://github.com/rgdevment/LinkUnbound/releases/latest). There are two: `aarch64` for Apple Silicon and `x86_64` for Intel — Apple menu › *About This Mac* says which one yours is. Homebrew picks by itself.

<details>
<summary><strong>Windows standalone: security warnings</strong></summary>

Since tabear is an independent open source project, the installer is signed with a self-signed certificate. Windows and your browser may show security warnings — this is normal and expected.

- **Browser:** Chrome/Edge may block the download — click Keep or Keep anyway.
- **SmartScreen:** Click More info → Run anyway (only happens once).
- **Why?** Code signing certificates cost $200–800/year. The code is 100% open source — you can inspect every line.

</details>

### Setup

**Windows:**

1. Run the installer; it registers tabear as a browser, starts it, and offers to remove a 1.x install if it finds one
2. In the settings window, under **Links**, click **Open Settings** beside *Choose tabear in Windows* — Windows Settings opens on tabear; make it the default
3. Done — every link now goes through tabear. The same page lets you pick it for `.html`, `.pdf` and other documents

**macOS:**

1. Launch **tabear** from Applications (or Spotlight); the settings window opens
2. In **Links**, click **Set** under *Set as the default browser*
3. macOS asks you to confirm the change → **Use "tabear"**
4. Done — every link now goes through tabear. Local `.html` and `.xhtml` files go through it too; `.pdf`, `.svg` and `.webp` only if you choose it for them

**Coming from 1.x?** Remove it before installing 2.0 — the Windows installer offers to — so the two do not fight over the same registration. The details are under [How It Works](#coming-from-1x).

---

## What It Does

<p align="center">
  <img src="resources/assets/screenshots/picker.gif" alt="A link is clicked inside a desktop application; the browser picker opens beside the cursor naming the address and the application it came from, and the link opens in the browser chosen" width="700"/>
</p>

**It becomes your default browser and asks.** tabear registers as the default browser on Windows and macOS, so every link clicked anywhere on the system reaches it first. The picker names the address and the application the link came from, and each browser carries the profile it will open in. It waits in the system tray (or the menu bar on macOS), starts at sign-in and stays out of the way.

### A browser picker in two looks

**Choose with the mouse or the keys `1`–`9`.** The picker opens beside your cursor as a classic list or as a mosaic of tiles that shows every profile at a glance. Hold **Shift** for a private window, `Ctrl+C` copies the address, `Esc` puts it away. Links clicked while it is open wait their turn.

![The browser picker in its two looks, a list and a mosaic of tiles, for a GitHub link that came from Slack: press 1, 2 or 3, hold Shift for a private window, and remember the choice for one time, a site or an app](resources/assets/store/screenshots/en/02-tiles.png)

### Rules per site, per app and per browser profile

**Set it once and never choose twice.** The picker remembers your choice at the reach you pick — this exact URL, this subdomain, the whole site, or everything a given app sends — and the **Rules** page lets you write one for a site you have not visited yet. When a rule decides, a small notice says which one, with an **Undo** for six seconds; it never takes the keyboard.

![Browser rules in tabear: Microsoft Teams, Slack, atlassian.net and figma.com open in Vivaldi's work profile, github.com and Google Sheets in Chrome's personal profile, and Proton Mail and YouTube in Firefox](resources/assets/store/screenshots/en/03-rules.png)

A rule covers one of four reaches: an exact address, a host (`mail.google.com`), a whole site (`google.com`, which covers `mail.google.com`, `drive.google.com` and the rest), or everything a given application sends. A document opened from your own disk has no site, so its rule covers its type instead: every `.pdf`, every `.html`. The narrowest reach that matches wins, and a rule scoped to an app wins over any domain rule — naming the origin is a deliberate statement, and a generic domain rule should not override it silently. Between two rules of the same reach, the one higher in the Rules page answers. A rule can also ask for a private window, if the browser has one.

**Microsoft SafeLinks are unwrapped** before any rule looks at them, so rules see the real destination, and the picker names it rather than the wrapper.

### Every browser, every profile

**Nothing to configure.** tabear finds the browsers installed on your system and reads the profiles of every Chromium-based browser — Chrome, Edge, Brave, Vivaldi and the rest — so each profile is its own choice. Each one opens a private window with the switch its browser family expects. Anything it does not find, you add by hand with its path and its arguments.

![The Browsers page in tabear: Google Chrome with two profiles, Mozilla Firefox and Vivaldi detected automatically, each able to open a private window, and a form to add any other browser by hand](resources/assets/store/screenshots/en/04-browsers.png)

### Light, dark, English or Spanish

**It looks like it belongs.** Light, dark or the system's theme; English or Spanish, detected on its own; the classic list or the mosaic; start at sign-in; a global shortcut to open Settings; and update checks in the background, which you can turn off.

![tabear settings: light and dark theme, English and Spanish, classic or tiles picker, launch at system startup, a global shortcut and quiet automatic updates](resources/assets/store/screenshots/en/05-settings.png)

### And the rest

- **Takes links from your other apps** — an application can send a link to `linkunbound://open?url=…` and it goes through your rules, even when tabear is not the default browser
- **Opens local documents** when you choose it for them — `.html`, `.pdf`, `.svg`, `.webp`, `.avif` and the rest on Windows, `.html`, `.xhtml`, `.pdf`, `.svg` and `.webp` on macOS — and a rule can send every document of one type to one browser: every `.pdf` in Firefox, say
- **Updates itself** — looks at the release feed in the background, says so in the picker and in Settings, and one press installs it; a Microsoft Store copy updates through the Store
- **Tells you when links are not arriving** — Settings explains why and offers the repair

---

## Privacy and Security

**Everything stays local.** tabear is built on a single, non-negotiable principle: your data never leaves your computer.

<p align="center">
  <img src="resources/assets/store/screenshots/en/06-private.png" alt="tabear the bear, mascot of tabear, private by design: nothing leaves your computer. No accounts, no subscriptions, no telemetry, no ads, no server, GPL-3.0, and rules and links stay local" width="92%"/>
</p>

- **Local-only storage** — browser list, rules and preferences stay on your machine
- **No link history** — links are routed in memory and never kept; errors go to a local, redacted log you share only if you choose to
- **No tracking** — no telemetry, no analytics, no hidden collection
- **No accounts** — no sign-up, no login, no profiles
- **Web links only from other apps** — `linkunbound://` accepts an `http` or `https` link and nothing else, and tells the sender nothing back
- **One network request** — a read-only check of the release feed the project publishes on GitHub for updates (no user data sent, works offline)

**By design, tabear will never have:** accounts, subscriptions, ads, cloud sync, or data collection of any kind.

For responsible disclosure and security contact info, see [SECURITY.md](SECURITY.md). Full privacy details in [PRIVACY.md](PRIVACY.md).

---

## How It Works

**Link click with a rule:** the browser opens at once, and a small notice in the corner says which rule decided, with an **Undo** for six seconds. The notice never takes the keyboard.

**Link click without a rule:** a picker appears near your cursor, showing where the link comes from and the app it was clicked in. Pick a browser with the mouse or `1`–`9`. Hold **Shift** (or pin it with the *Private* pill) to open a private window. To remember the choice, pick a reach first — *this URL*, *this subdomain*, *the whole site* or *from this app* — with the arrows or the pills, then pick the browser. `Ctrl+C` copies the address; `Esc` puts the picker away. Links clicked while it is open wait their turn.

**Settings (tray):** double-click the tray icon or right-click → Settings. Six pages:

- **Links** — whether the system sends links here, what is wrong when it does not and the button that fixes it; on Windows, the associations held
- **Rules** — every rule, the most precise one deciding; change where each opens, add one, remove one
- **Browsers** — what was detected, with profiles; hide, duplicate, or add a custom one with its arguments, and look for browsers again after installing one
- **Application** — theme, language, picker look, start at sign-in, the global shortcut, background update checks
- **Maintenance** — the two that destroy something: reset the configuration, and remove tabear from the system's list
- **About** — version, licence, the update button, the candidate-versions switch, the diagnostic report when something goes wrong, and support links

**Updates.** Every six hours the resident asks the release feed, without a window. A newer version shows up as a strip atop the picker and in About; **Update** downloads the signed installer and runs it, and the resident comes back on its own. A copy from the Microsoft Store updates through the Store; a Homebrew copy updates itself the same way as a downloaded one (the cask says `auto_updates`), and `brew upgrade` works as well. A winget copy updates itself too; its manifest keeps it out of `winget upgrade --all`, and `winget upgrade rgdevment.LinkUnbound` works when named. Turn the background check off under Application if you prefer to ask by hand.

**From another app.** An application can send a link to tabear even when it is not the default browser: open `linkunbound://open?url=` followed by the whole link encoded as one component — what `encodeURIComponent` does, or `utf8_percent_encode(url, NON_ALPHANUMERIC)` in Rust — `linkunbound://open?url=https%3A%2F%2Fexample.com%2Fa%3Fb%3D1`. Every `:`, `/`, `?`, `&`, `=`, `#`, `%` and `+` has to be encoded: an unencoded `&` or `#` cuts the link and an unencoded `+` arrives as a space. It goes through the same rules and picker as a click. Only `http` and `https` links are accepted; anything else is dropped. Ask the system whether the scheme exists before using it, and open the plain link when nothing answers: on Windows ask `AssocQueryStringW(ASSOCF_IS_PROTOCOL, …, L"linkunbound", L"open", …)` twice: `ASSOCSTR_EXECUTABLE` answers for the downloaded copy, and `ASSOCSTR_APPID` for the Microsoft Store one, which has no executable to name. Treat `OpenWith.exe` as no answer: that is Windows offering to choose an app; on macOS `NSWorkspace.urlForApplication(toOpen: URL(string: "linkunbound:")!)` is not `nil` while the app is installed.

**Architecture.** Two binaries, one package: a resident that receives the links and draws the picker, and a settings window opened on demand. How they talk to each other on each system is in [CONTRIBUTING.md](CONTRIBUTING.md#architecture).

### Coming from 1.x

2.0 is not compatible with the settings of the 1.x line, and does not promise to carry them over: it starts from what it can read and keeps the rest out of the way. On Windows it reads the rules and browsers of a standalone 1.x install where they are, and keeps a copy of the originals as `rules.1x.json` and `browsers.1x.json` before writing its own format; a copy installed from the Microsoft Store kept its files inside its package and they are not read. Going back to 1.x means restoring those copies over `rules.json` and `browsers.json`. Remove 1.x before installing 2.0 — the installer offers to — or the two fight over the same registration; a Store copy of 1.x has to be uninstalled by hand. On macOS 2.0 ships under the bundle identifier `dev.rgdevment.linkunbound`; 1.x was `com.rgdevment.linkunbound`, kept its files under that name, and nothing of it is read. macOS treats them as two applications: quit 1.x, remove it, then open Settings and set tabear as the default once more, and remove the old entry under System Settings → General → Login Items if one is left behind.

---

## FAQ

**Is tabear free?**
Yes. Completely free and open source. No premium tiers, no subscriptions, no paywalls — ever. That covers using it anywhere, including across a company. Only redistributing it inside a product of your own needs [separate terms](COMMERCIAL.md).

**Does it track my browsing?**
No. tabear does not track or transmit anything. Links are routed in memory and never logged. An address reaches the disk only inside a rule you asked it to remember for that exact address.

**Does it need internet?**
No. tabear works fully offline. The only network request is a lightweight update check against the release feed the project publishes on GitHub — no user data sent. The app works perfectly without a connection.

**Where is my data stored?**
Everything stays on your machine — `%USERPROFILE%\.tabear\` on Windows, the same folder for the Store build and the installer's, `~/Library/Application Support/LinkUnbound/` on macOS. Browser list (`browsers.json`), rules (`rules.json`), preferences (`preferences.json`), what the last update check found (`update.json`) and extracted icons. Removing the program keeps the rules and browsers unless you ask otherwise.

**Does it work with any browser?**
Yes. tabear detects all browsers registered with the operating system. You can also add custom browsers manually with any executable path and arguments.

**Can I use it with Microsoft SafeLinks?**
Yes. tabear unwraps SafeLinks before matching rules, so your rules work on the actual destination — and the picker names it, not the wrapper.

**Why do Teams and Outlook still open Edge?**
Both carry a setting of their own that sends links to whatever your default browser is, and that is the first thing to change: in Teams it lives under *Settings → Files and links*, and in classic Outlook under *File → Options → Advanced → «Open hyperlinks from Outlook in»*. Microsoft moves these menus about, so look for «link open preference» or «hyperlinks» if they are not where this says. Set that way, their links reach tabear like anybody else's.

What is left after that is a channel of Microsoft's own that hands links straight to Edge, skipping the default browser altogether, and Windows 11 no longer lets another application stand in the middle of it. When one of those arrives wrapped in a SafeLink it is unwrapped; the rest is Microsoft's to change.

**I do not see the tray icon on Windows.**
It is there, in the hidden icons behind the `^` at the right of the taskbar: Windows keeps every new application's icon in that overflow until you drag it onto the bar, or promote it under Settings → Personalization → Taskbar → Other system tray icons. Closing the settings window never stops the resident; only *Exit* in the tray menu does.

**Does the picker have a keyboard?**
Yes: `1`–`9` open a row, `Shift` holds a private window, `Ctrl+P` pins it, the arrows or `Tab` walk the reaches, `Ctrl+C` copies the address and `Esc` closes. A global shortcut (default `Alt+Shift+L`) opens Settings.

---

## Alternatives

Other browser pickers, so you can pick the one that fits. Platform and licence checked against each project in September 2026; everything else changes, so go and look.

| Project | Platform | Licence |
| :-- | :-- | :-- |
| [Finicky](https://github.com/johnste/finicky) | macOS | MIT |
| [Browserino](https://github.com/AlexStrNik/Browserino) | macOS | GPL-3.0 |
| [Browserosaurus](https://github.com/will-stone/browserosaurus) | macOS | GPL-3.0, no longer maintained |
| [BrowserPicker](https://github.com/mortenn/BrowserPicker) | Windows | MIT |
| [Browser Tamer](https://github.com/aloneguid/bt) | Windows, Linux | Apache-2.0 |
| [Junction](https://github.com/sonnyp/Junction) | Linux | GPL-3.0 |
| [Switchbar](https://switchbar.app/) | Windows, macOS | Freemium, closed source |
| [Choosy](https://choosy.app/) | macOS | Paid |
| [Velja](https://sindresorhus.com/velja) | macOS | Free, closed source |

What tabear does that most of these do not: **one build for Windows and macOS**, rules that match **the app a link came from** and not only its address, **browser profiles** detected on their own, and signed automatic updates. Finicky is configured in a file and is macOS only; Junction is Linux only; Browserosaurus now points its own readers at Browserino, which is macOS only too.

---

## Localization

tabear supports English and Spanish with automatic language detection. You can override the language in Settings.

**Help translate.** Anyone can bring tabear to their language, or fix a wording, without writing code: a language is a folder, `locales/<code>/`, that copies `locales/en/`, edited and sent from the GitHub website. The [translation guide](TRANSLATING.md) walks through it step by step. A translation with gaps is welcome, since what is missing shows in the base language or in English. The **Locales** check on every pull request reports how much of each language is translated, and `npm run locales` shows the same on your computer.

| Language | Tag   | Status   |
| :------- | :---: | :------: |
| English  | en    | Complete |
| Spanish  | es    | Complete |

Want to add your language, or fix a translation? Read the [translation guide](TRANSLATING.md), or open a [translation issue](https://github.com/rgdevment/LinkUnbound/issues/new/choose).

---

## Other Tools by the Same Author

Same idea, same terms: free, open source, no ads, no telemetry, everything local. If you like tabear, you might also find these useful:

<table>
  <tr>
    <td width="96" align="center">
      <a href="https://www.tisty.app/"><img src="app/src/assets/tisty.svg" alt="Tisty the beaver, mascot of Tisty, free open source notes, documents and tasks" width="72"/></a>
    </td>
    <td><b><a href="https://www.tisty.app/">Tisty</a></b> — Notes, documents and tasks kept as plain files on your own disk, readable without the application. Windows and macOS.</td>
  </tr>
  <tr>
    <td width="96" align="center">
      <a href="https://www.copanda.app/"><img src="app/src/assets/copanda.svg" alt="CoPanda the panda, mascot of CoPanda, free open source clipboard manager" width="72"/></a>
    </td>
    <td><b><a href="https://www.copanda.app/">CoPanda</a></b>, formerly CopyPaste — A local-first clipboard manager that keeps a searchable history and ignores what comes from a password manager. Windows and macOS.</td>
  </tr>
</table>

---

## Support the Project

tabear is free and will always be free. No ads, no premium tiers, no paywalls. If it saves you time and you want to support continued development, sponsor it on GitHub or buy me a coffee:

<p align="center">
  <a href="https://github.com/sponsors/rgdevment">
    <img src="https://img.shields.io/badge/GitHub-Sponsor-EA4AAA?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Sponsor on GitHub"/>
  </a>
  &nbsp;
  <a href="https://buymeacoffee.com/rgdevment">
    <img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buy-me-a-coffee&logoColor=black" alt="Buy Me a Coffee"/>
  </a>
</p>

Every contribution helps keep these tools alive and maintained. But if you can't or don't want to donate — that's completely fine. Star the repo, share it with someone, or just use it. That's enough.

---

## Want to Help?

Contributions are always appreciated:

- **Write Code** — Fix bugs or add features. See [CONTRIBUTING.md](CONTRIBUTING.md).
- **Translate** — Add your language or fix a text, with no code. See the [translation guide](TRANSLATING.md).
- **Report Bugs** — [Open an issue](https://github.com/rgdevment/LinkUnbound/issues/new).
- **Share Ideas** — Tell me what you wish this browser picker could do.

---

## License

**tabear** — A free, open source browser picker for Windows and macOS.
Copyright (C) 2026 Mario Hidalgo García (rgdevment)

This program comes with ABSOLUTELY NO WARRANTY.
This is free software, and you are welcome to redistribute it under certain conditions.
Distributed under the **GNU General Public License v3.0**. See [LICENSE](LICENSE) for details.

tabear is dual licensed. The GPL-3.0 covers everyone using, deploying,
auditing or forking it — which is almost everybody, and it costs nothing.
Redistributing it, or shipping it inside a product you distribute, needs
separate terms: see [COMMERCIAL.md](COMMERCIAL.md).

Contributions require a one-time [CLA](CLA.md); you keep the copyright on your
work.

What ships inside the binaries, each under its own licence, is listed in
[THIRD-PARTY-BUNDLED.md](THIRD-PARTY-BUNDLED.md); `npm run notices` writes it
from the lockfiles, together with
[THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md), the licence text of every
crate. The application carries both inside its own binary, under **About →
Third-party notices** and **About → Licence texts**, wherever it was installed
from and with no network.

---

I built tabear because I was tired of my OS not letting me choose which browser opens a link. This is a personal tool, built from a real need, shared because others might need it too. Free to use, free to inspect, free forever.

---

## Acknowledgements

The picker is drawn with [Slint](https://slint.dev), and the settings window runs on [Tauri](https://tauri.app).

<a href="https://slint.dev">
  <img src="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png" alt="Made with Slint" height="60"/>
</a>

---

## Project health

<p>
  <a href="https://github.com/rgdevment/LinkUnbound/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/rgdevment/LinkUnbound/ci.yml?style=flat-square&logo=github-actions&label=Build" alt="Build Status"/>
  </a>
  <a href="https://sonarcloud.io/summary/overall?id=rgdevment_LinkUnbound">
    <img src="https://img.shields.io/sonar/quality_gate/rgdevment_LinkUnbound?server=https%3A%2F%2Fsonarcloud.io&style=flat-square&logo=sonarcloud&label=Quality%20Gate" alt="Quality Gate"/>
  </a>
  <a href="https://github.com/rgdevment/LinkUnbound/actions/workflows/mutants-sweep.yml">
    <img src="https://img.shields.io/endpoint?style=flat-square&url=https%3A%2F%2Fraw.githubusercontent.com%2Frgdevment%2FLinkUnbound%2Fscore%2Fmutants.json" alt="Mutation score"/>
  </a>
  <a href="https://dashboard.stryker-mutator.io/reports/github.com/rgdevment/LinkUnbound/main">
    <img src="https://img.shields.io/endpoint?style=flat-square&label=window%20logic&url=https%3A%2F%2Fbadge-api.stryker-mutator.io%2Fgithub.com%2Frgdevment%2FLinkUnbound%2Fmain" alt="Window mutation score"/>
  </a>
  <a href="https://sonarcloud.io/summary/overall?id=rgdevment_LinkUnbound">
    <img src="https://img.shields.io/sonar/coverage/rgdevment_LinkUnbound?server=https%3A%2F%2Fsonarcloud.io&style=flat-square&logo=sonarcloud&label=Coverage" alt="Coverage"/>
  </a>
</p>
