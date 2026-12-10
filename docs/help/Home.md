<p align="center">
  <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/app/src-tauri/icons/128x128.png" width="110" height="110" alt="tabear"/>
</p>

<h1 align="center">The tabear wiki</h1>

<p align="center"><strong>You choose which browser opens every link.</strong><br/>No accounts. No subscriptions. No telemetry. No cloud.</p>

<p align="center"><strong>English</strong> · <a href="Inicio">Español</a></p>

---

You click a link in Teams, Slack, an email or a PDF, and it opens in whatever browser the system decided, in whatever profile was open last. Work ends up in your personal browser, personal things end up in the work one, and changing the default browser every week is not a plan.

tabear makes itself the default browser and then asks **you**. If you already have a rule for that link, the right browser opens at once. If not, a small picker appears next to your pointer (on Wayland, where your desktop places it) and you choose with a click or a key, in a normal or a private window, in the profile you want.

It runs on **Windows**, **macOS** and **Linux**, it's free and open source, and the links you open never leave your computer.

![A link clicked in a chat opens the picker, with Chrome, Edge and Firefox and their profiles, Brave and Zen, and the work profile gets chosen](https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/picker-hero-en.webp)

## In 30 seconds

1. [[Install it|Installation]] from the Microsoft Store, with winget, with Homebrew or from a `.deb` or `.rpm` package.
2. Make it the default browser: the settings window walks you through it ([[First steps|First-Steps]]).
3. Click any link. The picker appears; press a browser's key or click it.
4. Want it to stop asking for that site? Pick a reach (*The whole site*, *From Slack*…) before you choose the browser. That's a rule.

## Getting started

- [[Installation]]: Microsoft Store, winget, Homebrew, a direct download or a Linux package.
- [[First steps|First-Steps]]: making it the default browser, and where the app lives.
- [[How it works|How-It-Works]]: what happens between your click and the browser opening.

## Everyday use

| | |
| :-- | :-- |
| [The picker](The-Picker) | Choosing a browser, private windows, the six looks, grouped profiles and every key |
| [Rules](Rules) | The four reaches, which rule wins, and the notice with *Undo* |
| [Browsers and profiles](Browsers-and-Profiles) | What it detects, Chromium profiles, and adding a browser by hand |
| [Settings](Settings) | The six pages of the settings window |
| [Links from other apps](Links-From-Other-Apps) | The `linkunbound://` address, for developers and power users |

## Your data and your copy

- [[Privacy]]: what is stored, where, and the one network request the app makes.
- [[Updates]]: how it updates itself, release candidates, the Store and Homebrew.
- [[Coming from 1.x|Coming-From-1.x]]: what 2.0 reads from the old version and what it leaves behind.

## When something goes wrong

- [[Troubleshooting]]: links that don't arrive, Teams and Outlook opening Edge, a browser that isn't listed, and how to put a report together.
- [[FAQ]]
- [[How to help|How-to-Help]]: report bugs, suggest ideas, translate or write code.

## Why it exists

There is no company behind tabear. It's one developer who got tired of the operating system deciding which browser opens a link, built a tool to fix it, and shared it with whoever has the same itch. That's why there are no ads, no telemetry, no accounts and no premium version: what you install is the whole application, and the only thing it ever asks the network is whether a new version exists.

---

tabear is free and open source under the GPL-3.0. The source, the issues and the releases are in the [main repository](https://github.com/rgdevment/LinkUnbound), and the project page is [tabear.app](https://www.tabear.app/).
