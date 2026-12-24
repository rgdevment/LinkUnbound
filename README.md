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

**No accounts. No subscriptions. No ads. Everything stays on your computer.**

**English** · [Español](https://www.tabear.app/es/)

<p>
  <a href="https://github.com/rgment-dev/LinkUnbound/releases"><img src="https://img.shields.io/github/v/release/rgment-dev/LinkUnbound?include_prereleases&style=flat-square&label=Latest&color=0078D4" alt="Latest Release"/></a>
  <img src="https://img.shields.io/badge/Platform-Windows-0078D4?style=flat-square" alt="Platform: Windows"/>
  <img src="https://img.shields.io/badge/Platform-macOS-000000?style=flat-square&logo=apple" alt="Platform: macOS"/>
  <img src="https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black" alt="Platform: Linux"/>
  <a href="#license"><img src="https://img.shields.io/github/license/rgment-dev/LinkUnbound?style=flat-square&color=lightgrey" alt="License GPL-3.0"/></a>
  <a href="https://github.com/sponsors/rgment-dev"><img src="https://img.shields.io/badge/GitHub-Sponsor-EA4AAA?style=flat-square&logo=githubsponsors&logoColor=white" alt="Sponsor on GitHub"/></a>
  <a href="https://buymeacoffee.com/rgdevment"><img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-☕-FFDD00?style=flat-square&logo=buy-me-a-coffee&logoColor=black" alt="Buy Me a Coffee"/></a>
</p>

<p>
  <img src="resources/assets/screenshots/picker-hero-en.webp" alt="A link clicked in a Slack chat opens the TaBear picker with the bear peeking over it: Chrome, Edge and Firefox with their profiles, Brave and Zen, and the work profile in Edge gets chosen" width="700"/>
</p>

<p align="center">
  <a href="https://apps.microsoft.com/detail/9N9F7C8Q43KC"><img src="https://img.shields.io/badge/Windows-Microsoft_Store-0078D4?style=for-the-badge&logo=microsoft" alt="Get TaBear from Microsoft Store"/></a>
  &nbsp;
  <a href="#quick-install"><img src="https://img.shields.io/badge/Windows-winget-0078D4?style=for-the-badge&logo=windows" alt="Install TaBear with winget on Windows"/></a>
  &nbsp;
  <a href="#quick-install"><img src="https://img.shields.io/badge/macOS-Homebrew-FBB040?style=for-the-badge&logo=homebrew&logoColor=black" alt="Install TaBear via Homebrew on macOS"/></a>
  &nbsp;
  <a href="#quick-install"><img src="https://img.shields.io/badge/Linux-.deb_·_.rpm-FCC624?style=for-the-badge&logo=linux&logoColor=black" alt="Install TaBear on Linux with a .deb or .rpm package"/></a>
</p>

<p align="center">
  <sub>Direct installers on <a href="https://github.com/rgment-dev/LinkUnbound/releases/latest">GitHub Releases</a> (Windows <code>.exe</code> · macOS <code>.dmg</code> · Linux <code>.deb</code> and <code>.rpm</code>) · Site &amp; docs at <a href="https://www.tabear.app/"><b>www.tabear.app</b></a></sub>
</p>

</div>

---

You click a work link in Slack and it opens in your personal browser. Again. **TaBear** (formerly LinkUnbound) fixes that: it sends each link to the browser and profile you chose for that site or that app, and when there is no rule, it asks you with a small picker beside your cursor.

I'm one developer who got tired of the system choosing the wrong browser. Tools like Velja, Choosy or Browserosaurus only run on macOS; this one runs on Windows, macOS and Linux, with the same rules. (On Linux with Wayland, the picker opens in the middle of the screen.)

## Quick Install

**Windows**: get it from the [Microsoft Store](https://apps.microsoft.com/detail/9N9F7C8Q43KC), which also keeps it up to date, or with winget:

```powershell
winget install tabear
```

**macOS**: signed and notarized; Homebrew picks the right build for Apple Silicon or Intel:

```bash
brew tap rgment-dev/tap
brew trust rgment-dev/tap
brew install --cask rgment-dev/tap/tabear
```

**Linux (beta)**: download the `.deb` or `.rpm` from [GitHub Releases](https://github.com/rgment-dev/LinkUnbound/releases/latest) (`x86_64` for Intel and AMD, `aarch64` for ARM) and install it:

```bash
# Ubuntu, Debian
sudo apt install ./tabear-*-linux-x86_64.deb
# Fedora
sudo dnf install ./tabear-*-linux-x86_64.rpm
```

It needs GNOME or KDE Plasma on Ubuntu 24.04 or newer, Debian 13 or Fedora: see [what your desktop needs](https://www.tabear.app/docs/installation/#what-your-desktop-needs). It has only been tested in virtual machines, so if you run it on a real one, [tell me how it goes](https://github.com/rgment-dev/LinkUnbound/issues/new/choose).

**Direct download**: the Windows `.exe` (self-signed) and the macOS `.dmg` are on [GitHub Releases](https://github.com/rgment-dev/LinkUnbound/releases/latest) too. TaBear needs Windows 10 or 11, or macOS 13 or later.

**Then make it your default browser** in **Settings → Defaults**, so links reach it. Coming from LinkUnbound 1.x? Remove it first: see the [migration notes](https://www.tabear.app/docs/coming-from-1x/).

## What makes TaBear different

- **Send an app to a profile.** Links from Slack or Teams to your work profile, `github.com` to another, every `.pdf` to Firefox.
- **Change your mind.** When a rule opens a link, a quiet notice gives you six seconds to undo the rule.
- **See where you are going.** Microsoft SafeLinks are unwrapped first, so your rules work with the real address.
- **Pick without the mouse.** `Enter` or a number opens the link, holding `Shift` opens it in a private window, `Ctrl+C` (`⌘C` on a Mac) copies it, `Esc` closes the picker.
- **Use the browsers you have.** Chrome, Edge, Brave, Vivaldi, Firefox and their relatives appear with their profiles (on macOS 27 or later, some need you to press **Read profiles** first), and you can add any other by hand.
- **Call it from your own app** with `tabear://open?url=…`: [how to do it](https://www.tabear.app/docs/links-from-other-apps/).

![Browser rules in TaBear: Teams, Slack, Atlassian and Figma routed to Vivaldi Work, GitHub and Google Sheets to Chrome Personal, Proton Mail and YouTube to Firefox](resources/assets/store/screenshots/en/03-rules.png)

## Privacy & Architecture

Links are routed in memory and no history is kept. Your rules and settings are plain JSON files on your disk. TaBear uses the network only to check for a new version and to download it when you press **Update**, or on its own if you turned that on. You can turn the background check off: [PRIVACY.md](PRIVACY.md) has every detail.

It is written in Rust: a small resident app drawn with [Slint](https://slint.dev), and a settings window built with [Tauri](https://tauri.app) that opens only when you ask for it. See the [architecture](CONTRIBUTING.md#architecture), and [SECURITY.md](SECURITY.md) to report a vulnerability.

## Alternatives

Other browser pickers, so you can pick the one that fits. Platform and license checked against each project in December 2026.

| Project | Platform | License |
| :-- | :-- | :-- |
| [Finicky](https://github.com/johnste/finicky) | macOS | MIT |
| [Browserino](https://github.com/AlexStrNik/Browserino) | macOS | GPL-3.0 |
| [Browserosaurus](https://github.com/will-stone/browserosaurus) | macOS | GPL-3.0, no longer maintained |
| [BrowserPicker](https://github.com/mortenn/BrowserPicker) | Windows | MIT |
| [Junction](https://github.com/sonnyp/Junction) | Linux | GPL-3.0 |
| [Switchbar](https://webcatalog.io/en/switchbar) | Windows, macOS | Free, closed source |
| [Choosy](https://choosy.app/) | macOS | Paid |
| [Velja](https://sindresorhus.com/velja) | macOS | Paid, closed source |

If you only ever use one browser, you do not need a picker. Full comparison at [tabear.app/compare](https://www.tabear.app/compare/).

## Documentation

The full manual is at [tabear.app/docs](https://www.tabear.app/docs/), in English and Spanish. Good places to start: [which rule wins](https://www.tabear.app/docs/rules/#which-rule-wins), [browsers and profiles](https://www.tabear.app/docs/browsers-and-profiles/) and [Teams or Outlook still opening Edge](https://www.tabear.app/docs/troubleshooting/).

## Contributing & Translating

Found a bug, miss something, or want TaBear in your language? [Open an issue](https://github.com/rgment-dev/LinkUnbound/issues/new/choose), in English or Spanish. Every pull request starts from one, and [CONTRIBUTING.md](CONTRIBUTING.md) covers the rest. Coding agents follow [AGENTS.md](AGENTS.md).

TaBear speaks English and Spanish today. A language is a folder of text files, no code needed: see [TRANSLATING.md](TRANSLATING.md).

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
  <a href="https://github.com/rgment-dev/LinkUnbound/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/rgment-dev/LinkUnbound/ci.yml?style=flat-square&logo=github-actions&label=Build" alt="Build Status"/></a>
  <a href="https://sonarcloud.io/summary/overall?id=rgdevment_LinkUnbound"><img src="https://img.shields.io/sonar/quality_gate/rgdevment_LinkUnbound?server=https%3A%2F%2Fsonarcloud.io&style=flat-square&logo=sonarcloud&label=Quality%20Gate" alt="Quality Gate"/></a>
  <a href="https://github.com/rgment-dev/LinkUnbound/actions/workflows/mutants-sweep.yml"><img src="https://img.shields.io/endpoint?style=flat-square&url=https%3A%2F%2Fraw.githubusercontent.com%2Frgment-dev%2FLinkUnbound%2Fscore%2Fmutants.json" alt="Mutation score"/></a>
  <a href="https://dashboard.stryker-mutator.io/reports/github.com/rgdevment/LinkUnbound/main"><img src="https://img.shields.io/endpoint?style=flat-square&label=window%20logic&url=https%3A%2F%2Fbadge-api.stryker-mutator.io%2Fgithub.com%2Frgdevment%2FLinkUnbound%2Fmain" alt="Window mutation score"/></a>
  <a href="https://sonarcloud.io/summary/overall?id=rgdevment_LinkUnbound"><img src="https://img.shields.io/sonar/coverage/rgdevment_LinkUnbound?server=https%3A%2F%2Fsonarcloud.io&style=flat-square&logo=sonarcloud&label=Coverage" alt="Coverage"/></a>
</p>

## License

Copyright (C) 2026 Mario Hidalgo García (rgdevment). This program comes with ABSOLUTELY NO WARRANTY. Dual licensed: under the **GPL-3.0** ([LICENSE](LICENSE)) anyone can use, deploy, audit, change and redistribute TaBear for free, including across a company. You need separate terms only to ship it inside a product you do not license under the GPL ([COMMERCIAL.md](COMMERCIAL.md)).

AI reciprocity (training, research, and study): see [ART.md](ART.md).

Contributions require a one-time [CLA](CLA.md) (you keep your copyright). What ships inside the binaries is listed in [THIRD-PARTY-BUNDLED.md](THIRD-PARTY-BUNDLED.md) and [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md), and inside the app under **About**. Picker built with [Slint](https://slint.dev), settings window with [Tauri](https://tauri.app).
