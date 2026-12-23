<div align="center">

<p>
  <img src="app/src-tauri/icons/icon.png" alt="TaBear, free open source browser picker for Windows, macOS and Linux" width="96" height="96"/>
</p>

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="resources/assets/brand/wordmark-dark.svg"/>
    <img src="resources/assets/brand/wordmark-light.svg" alt="TaBear" height="64"/>
  </picture>
</p>

# TaBear — Free Open Source Browser Picker for Windows, macOS and Linux

**Choose which browser opens every link. Rules per site, per app and per browser profile, and a small picker beside your cursor for everything else.**

**No accounts. No subscriptions. No telemetry. Everything stays on your computer.**

**English** · [Español](https://www.tabear.app/es/)

<p>
  <a href="https://github.com/rgdevment/LinkUnbound/releases"><img src="https://img.shields.io/github/v/release/rgdevment/LinkUnbound?include_prereleases&style=flat-square&label=Latest&color=0078D4" alt="Latest Release"/></a>
  <img src="https://img.shields.io/badge/Platform-Windows-0078D4?style=flat-square" alt="Platform: Windows"/>
  <img src="https://img.shields.io/badge/Platform-macOS-000000?style=flat-square&logo=apple" alt="Platform: macOS"/>
  <img src="https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black" alt="Platform: Linux"/>
  <a href="#license"><img src="https://img.shields.io/github/license/rgdevment/LinkUnbound?style=flat-square&color=lightgrey" alt="License GPL-3.0"/></a>
  <a href="https://github.com/sponsors/rgdevment"><img src="https://img.shields.io/badge/GitHub-Sponsor-EA4AAA?style=flat-square&logo=githubsponsors&logoColor=white" alt="Sponsor on GitHub"/></a>
  <a href="https://buymeacoffee.com/rgdevment"><img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-☕-FFDD00?style=flat-square&logo=buy-me-a-coffee&logoColor=black" alt="Buy Me a Coffee"/></a>
</p>

<p>
  <img src="resources/assets/screenshots/picker-hero-en.webp" alt="A link clicked in a Slack chat opens the TaBear picker with the bear peeking over it: Chrome, Edge and Firefox with their profiles, Brave and Zen, and the work profile in Edge gets chosen" width="700"/>
</p>

<p align="center">
  <a href="https://apps.microsoft.com/detail/9N9F7C8Q43KC"><img src="https://img.shields.io/badge/Windows-Microsoft_Store-0078D4?style=for-the-badge&logo=microsoft" alt="Get TaBear from Microsoft Store"/></a>
  &nbsp;
  <a href="#quick-install--setup"><img src="https://img.shields.io/badge/Windows-winget-0078D4?style=for-the-badge&logo=windows" alt="Install TaBear with winget on Windows"/></a>
  &nbsp;
  <a href="#quick-install--setup"><img src="https://img.shields.io/badge/macOS-Homebrew-FBB040?style=for-the-badge&logo=homebrew&logoColor=black" alt="Install TaBear via Homebrew on macOS"/></a>
  &nbsp;
  <a href="#quick-install--setup"><img src="https://img.shields.io/badge/Linux-.deb_·_.rpm-FCC624?style=for-the-badge&logo=linux&logoColor=black" alt="Install TaBear on Linux with a .deb or .rpm package"/></a>
</p>

<p align="center">
  <sub>Direct installers on <a href="https://github.com/rgdevment/LinkUnbound/releases/latest">GitHub Releases</a> (Windows <code>.exe</code> · macOS <code>.dmg</code> · Linux <code>.deb</code> and <code>.rpm</code>) · Site &amp; docs at <a href="https://www.tabear.app/"><b>www.tabear.app</b></a></sub>
</p>

</div>

---

**TaBear** (formerly LinkUnbound) is a free, open source browser picker built for people who live in more than one browser or profile. Unlike macOS-only tools such as Velja, Choosy or Browserosaurus, it works the same way on **Windows, macOS and Linux**: rules send links to a browser or profile by the app they came from (Teams, Slack, Outlook) or by site, Microsoft SafeLinks are unwrapped first, and an instant picker appears beside your cursor for everything else.

## Quick Install & Setup

**Requirements:** Windows 10/11, macOS 13 (Ventura)+, or a Linux desktop as described below, and at least two browsers installed.

**Windows — Microsoft Store** *(recommended)*: [Get it from Microsoft Store](https://apps.microsoft.com/detail/9N9F7C8Q43KC) — one click, automatic updates, no SmartScreen warnings.

**Windows — winget:** installs the release build, and TaBear updates itself afterwards (its package ID, `rgdevment.LinkUnbound`, keeps the old name because winget cannot rename IDs):

```powershell
winget install tabear
```

**macOS — Homebrew** *(signed and notarized; picks Apple Silicon or Intel automatically)*:

```bash
brew tap rgdevment/tap
brew trust rgdevment/tap
brew install --cask tabear
```

**macOS pre-releases** go out as the `tabear-beta` cask ([installation guide](https://www.tabear.app/docs/installation/)).

**Linux (beta) — `.deb` or `.rpm`:** download the package for your machine from [GitHub Releases](https://github.com/rgdevment/LinkUnbound/releases/latest) (`x86_64` for Intel and AMD, `aarch64` for ARM) and install it with your package manager; TaBear updates itself afterwards, and the system asks for your password each time:

```bash
# Ubuntu, Debian
sudo apt install ./tabear-[0-9]*-linux-x86_64.deb
# Fedora
sudo dnf install ./tabear-[0-9]*-linux-x86_64.rpm
```

On Linux TaBear needs GNOME or KDE Plasma, on Wayland or X11, with WebKitGTK 4.1 at 2.44 or newer: Ubuntu 24.04 or newer, Debian 13 or Fedora. On Wayland, the global shortcut goes through the desktop's GlobalShortcuts portal (GNOME 48 or newer, Plasma 6); on GNOME 46 you set it as a custom shortcut instead. The tray icon is a StatusNotifierItem: Plasma shows it, and GNOME needs the AppIndicator extension, which Ubuntu turns on. If the settings window comes up black with NVIDIA's driver, start TaBear with `LINKUNBOUND_SAFE_GRAPHICS=1` ([troubleshooting](https://www.tabear.app/docs/troubleshooting/)).

Linux support is new and has only been tested in virtual machines (Ubuntu 24.04 and 26.04, Debian 13 and Fedora with KDE, on GNOME and KDE with Wayland and X11), so real hardware and other desktops may still hold surprises. Tell us how it goes: [report a bug](https://github.com/rgdevment/LinkUnbound/issues/new?template=bug_report.yml) or [ask a question](https://github.com/rgdevment/LinkUnbound/issues/new?template=question.yml).

**Direct download:** standalone Windows `.exe` (self-signed), macOS `.dmg` (`aarch64` for Apple Silicon, `x86_64` for Intel) and Linux `.deb` and `.rpm` (`x86_64` and `aarch64`) on [GitHub Releases](https://github.com/rgdevment/LinkUnbound/releases/latest).

**Setup:** Open **Settings → Links** and make TaBear your default browser — Windows opens Default Apps straight to it, macOS asks you to confirm **Use "TaBear"**, and on Linux TaBear takes the role for your account and opens the system's Default Applications so you can check it. Upgrading from 1.x? Remove it first: the Windows installer offers to, and a Store copy of 1.x is removed by hand ([migration notes](https://www.tabear.app/docs/coming-from-1x/)).

## What makes TaBear different

- **Windows, macOS and Linux, one app** — the same rules, picker and settings on all three, and it updates itself (or through the Store, if that is where you got it).
- **Rules by source app, site or file type** — send everything from Teams or Slack to your work profile, or every `.pdf` to Firefox; when a rule runs, a quiet corner notice gives you 6 seconds to **Undo**.
- **Microsoft SafeLinks unwrapped** — stripped before any rule is evaluated, so routing matches the real destination and the picker shows where you are actually headed.
- **Profiles auto-detected** — Chrome, Edge, Brave, Vivaldi and the other Chromium browsers, and Firefox and its relatives, appear with their profiles, grouped or each as its own choice; `Shift` opens a private window, and you can add any custom browser by hand.
- **Keyboard-first picker** — opens beside your cursor (on Wayland, where your desktop places it) in one of six looks, from cards to a plain list (`1`–`9` to pick, `Shift` for private, `Ctrl+C` to copy, `Esc` to dismiss).
- **Accepts links from other apps** — send any `http`/`https` link through `tabear://open?url=…` even when TaBear is not the system default ([integration guide](https://www.tabear.app/docs/links-from-other-apps/)).

![Browser rules in TaBear: Teams, Slack, Atlassian and Figma routed to Vivaldi Work, GitHub and Google Sheets to Chrome Personal, Proton Mail and YouTube to Firefox](resources/assets/store/screenshots/en/03-rules.png)

## Privacy & Architecture

Two small Rust binaries ship in one package: a lightweight resident drawn with [Slint](https://slint.dev) (tray/menu bar, picker, notice) and an on-demand settings window built with [Tauri](https://tauri.app).

Links are routed in memory and no history is kept; an address reaches the disk only inside a rule you asked it to remember, and errors go to a local, redacted log you share only if you choose to. Your rules, browser list and preferences live as plain JSON on your own disk (`%USERPROFILE%\.tabear\` on Windows, `~/Library/Application Support/LinkUnbound/` on macOS, `~/.local/share/LinkUnbound/` on Linux). The network is used only to check for updates and to download one when you press **Update**, or on its own if you turned that on; no user data is sent, and you can turn the background check off in Settings.

Read the full details in [PRIVACY.md](PRIVACY.md), [SECURITY.md](SECURITY.md) and [CONTRIBUTING.md#architecture](CONTRIBUTING.md#architecture).

## Alternatives

Other browser pickers, so you can pick the one that fits. Platform and license checked against each project in September 2026.

| Project | Platform | License |
| :-- | :-- | :-- |
| [Finicky](https://github.com/johnste/finicky) | macOS | MIT |
| [Browserino](https://github.com/AlexStrNik/Browserino) | macOS | GPL-3.0 |
| [Browserosaurus](https://github.com/will-stone/browserosaurus) | macOS | GPL-3.0, no longer maintained |
| [BrowserPicker](https://github.com/mortenn/BrowserPicker) | Windows | MIT |
| [Junction](https://github.com/sonnyp/Junction) | Linux | GPL-3.0 |
| [Switchbar](https://webcatalog.io/en/switchbar) | Windows, macOS | Freemium, closed source |
| [Choosy](https://choosy.app/) | macOS | Paid |
| [Velja](https://sindresorhus.com/velja) | macOS | Free, closed source |

If you only ever use one browser, you do not need a picker. Full comparison at [tabear.app/compare](https://www.tabear.app/compare/).

## Documentation

- [Overview](https://www.tabear.app/docs/) — every page of the manual, in English and Spanish
- [The picker & shortcuts](https://www.tabear.app/docs/the-picker/) — the six looks, keyboard controls, private windows
- [How it works](https://www.tabear.app/docs/how-it-works/) — from your click to the browser, SafeLinks, what it cannot intercept
- [Rules](https://www.tabear.app/docs/rules/) — the four reaches, which rule wins, the Undo notice
- [Browsers & profiles](https://www.tabear.app/docs/browsers-and-profiles/) — auto-detection, profiles, custom browsers
- [Links from other apps](https://www.tabear.app/docs/links-from-other-apps/) — calling `tabear://open?url=…` from another app
- [Migrating from 1.x](https://www.tabear.app/docs/coming-from-1x/) — upgrading cleanly on Windows and macOS
- [FAQ](https://www.tabear.app/docs/faq/) & [Troubleshooting](https://www.tabear.app/docs/troubleshooting/) — common questions, tray icon, Teams/Outlook Edge links

## Contributing & Translating

Bug reports, ideas, code and translations are always welcome — TaBear ships in English and Spanish today, and adding a language requires no code. **Every pull request starts from an issue:** [open one](https://github.com/rgdevment/LinkUnbound/issues/new/choose), or pick one that is open. [CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test and send a change, [TRANSLATING.md](TRANSLATING.md) how to add or refine a translation, and coding agents follow [AGENTS.md](AGENTS.md).

## Other Tools by the Same Author

<table>
  <tr>
    <td width="96" align="center"><a href="https://www.tisty.app/"><img src="app/src/assets/tisty.svg" alt="Tisty the beaver, mascot of Tisty" width="72"/></a></td>
    <td><b><a href="https://www.tisty.app/">Tisty</a></b> — Local-first notes, documents and tasks stored as plain files on your disk. Windows and macOS.</td>
  </tr>
  <tr>
    <td width="96" align="center"><a href="https://www.copanda.app/"><img src="app/src/assets/copanda.svg" alt="CoPanda the panda, mascot of CoPanda" width="72"/></a></td>
    <td><b><a href="https://www.copanda.app/">CoPanda</a></b> (formerly CopyPaste) — Local-first clipboard manager with searchable history that ignores password managers. Windows and macOS.</td>
  </tr>
</table>

## Project health

<p>
  <a href="https://github.com/rgdevment/LinkUnbound/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/rgdevment/LinkUnbound/ci.yml?style=flat-square&logo=github-actions&label=Build" alt="Build Status"/></a>
  <a href="https://sonarcloud.io/summary/overall?id=rgdevment_LinkUnbound"><img src="https://img.shields.io/sonar/quality_gate/rgdevment_LinkUnbound?server=https%3A%2F%2Fsonarcloud.io&style=flat-square&logo=sonarcloud&label=Quality%20Gate" alt="Quality Gate"/></a>
  <a href="https://github.com/rgdevment/LinkUnbound/actions/workflows/mutants-sweep.yml"><img src="https://img.shields.io/endpoint?style=flat-square&url=https%3A%2F%2Fraw.githubusercontent.com%2Frgdevment%2FLinkUnbound%2Fscore%2Fmutants.json" alt="Mutation score"/></a>
  <a href="https://dashboard.stryker-mutator.io/reports/github.com/rgdevment/LinkUnbound/main"><img src="https://img.shields.io/endpoint?style=flat-square&label=window%20logic&url=https%3A%2F%2Fbadge-api.stryker-mutator.io%2Fgithub.com%2Frgdevment%2FLinkUnbound%2Fmain" alt="Window mutation score"/></a>
  <a href="https://sonarcloud.io/summary/overall?id=rgdevment_LinkUnbound"><img src="https://img.shields.io/sonar/coverage/rgdevment_LinkUnbound?server=https%3A%2F%2Fsonarcloud.io&style=flat-square&logo=sonarcloud&label=Coverage" alt="Coverage"/></a>
</p>

## License

Copyright (C) 2026 Mario Hidalgo García (rgdevment). This program comes with ABSOLUTELY NO WARRANTY. Dual licensed: the **GPL-3.0** ([LICENSE](LICENSE)) covers everyone using, deploying, auditing or forking TaBear — including across a company — for free; redistributing it, or shipping it inside a product you distribute, needs separate terms ([COMMERCIAL.md](COMMERCIAL.md)).

AI reciprocity (training, research, and study): see [ART.md](ART.md).

Contributions require a one-time [CLA](CLA.md) (you keep your copyright). What ships inside the binaries is listed in [THIRD-PARTY-BUNDLED.md](THIRD-PARTY-BUNDLED.md) and [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md), and inside the app under **About**. Picker built with [Slint](https://slint.dev), settings window with [Tauri](https://tauri.app).

Built by one developer who got tired of the OS choosing the wrong browser — free to use, free to inspect, free forever.
