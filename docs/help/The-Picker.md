# The picker

The picker is the small window that appears when a link has no [[rule|Rules]]: next to your pointer, or in the middle of the screen if you prefer (on Wayland, wherever your desktop places it). It's built to be answered in one keystroke and then get out of the way.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/picker-tabear-en-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/picker-tabear-en-light.png" alt="The picker in the TaBear look, with the Chrome and Firefox profiles grouped under their browser, the first destination lit, and at the foot what is remembered, under the sentence that says what will happen"/>
  </picture>
</p>

## What it shows

- **The address**, with the site's domain standing out, already unwrapped if it came inside a SafeLink. If the destination can only be known once it's opened, it says *Wrapped link: the real destination is known once it opens*.
- **Where it came from**: *From Slack*, *From Outlook*… The app that was in front when you clicked.
- **Your browsers and their profiles**, each with its key. The names are short: *Google Chrome* shows as *Chrome*, and you can write another on the browser's screen.
- **What will happen**, at the foot: *Just this time, in Chrome*, for example. It changes as you move.

## Opening the link

| Action | What it does |
| :-- | :-- |
| Click a browser or a profile, or press its **key** | Opens the link there |
| **`Enter`** | Opens the destination that is lit. The first one is lit from the start |
| **`↑`** **`↓`** | Move between destinations. In TaBear and Tiles they jump from one row of cards to the next |
| **`Home`** and **`End`** | Go to the first and the last destination |
| **`←`** **`→`** | In TaBear, Tiles and Compact they move between destinations, profiles included; in the other looks they change the reach |
| **`Tab`** and **`Shift+Tab`** | Change the reach, in every look |
| Hold **`Shift`** while choosing | Opens it in a **private window** |
| **`Ctrl+P`** (`⌘P` on a Mac), or the **Open privately** button | Pins the private window, so you don't have to hold Shift |
| **`Ctrl+C`** (`⌘C`), or *Copy the address* | Copies the link and opens nothing |
| **`Esc`**, or click outside | Closes a «+N» list or the **More** menu if one is open; otherwise puts the picker away without opening anything |

The mouse and the arrows light the same destination: wherever one leaves it, the other carries on. Point at the buttons at the top (open privately, copy, close) and each says its key.

### The keys

Every destination has its key: first `1`–`9`, then `Q W E R T Y`, `A S D F G H` and `Z X C V B N`. The keys follow the order of **Settings › Browsers**, and each profile can have its own on its browser's screen. A profile's key is the same in every look, grouped or not.

A browser without a private mode (or a custom one without its *private window argument*) can't be opened privately; TaBear won't guess the switch, because a wrong one makes some browsers open an error page. In private, the arrows skip those browsers, and choosing one opens nothing: the foot says *… opens no private windows: choose another*.

## Remembering the choice: reaches

At the foot of the picker there's a row of **reaches**. The one selected decides what happens *after* the link opens:

| Reach | Remembers | Example |
| :-- | :-- | :-- |
| **Just this time** (default) | Nothing | — |
| **This URL** | This exact address, query included | `https://docs.google.com/document/d/abc` |
| **Subdomain** | Every link on this host | `docs.google.com` |
| **The whole site** | The site and all its subdomains | `google.com`, which covers `mail.`, `drive.`, `docs.`… |
| **Starts with**, **Ends with** or **Contains** | The addresses with that piece, taken from the link | Everything that starts with `github.com/my-team` |
| **From Slack** (the app's name) | Every link that app sends, whatever the address | Everything from Slack |

The row shows *Just this time*, *The whole site*, *This URL* and *Subdomain*; **More** holds the rest. The ones that make no sense for that link can't be chosen. Move between reaches with **`Tab`** and **`Shift+Tab`**, or click them, *then* pick the browser. The sentence above them says what you're about to do: *Just this time, in Chrome*, *Everything on google.com will always open in Chrome*…

If you also had the private window on, the rule opens privately every time.

> **Careful with *This URL*.** It keeps the whole address. If the link carries a session or a password-reset token, choose the subdomain or the site instead.

How rules compete and how to change them later is in [[Rules]].

## Grouped profiles and «+N»

With **Grouped**, in **Settings › Browsers**, each browser takes a single spot: choosing it opens its default profile, and the other profiles sit beside it, each with its key. When they don't all fit, the last spot says **«+N»** (*+3 more profiles*): click it to see the rest, or move there with the arrows and they come out. With **Separate**, each profile takes its own spot.

Keys and Compact always show each profile on its own, because in them each profile is a key or an icon of its own. A browser with a single profile shows just its name.

## Six looks

Under **Settings › Appearance › Look**:

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-look-en-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-look-en-light.png" alt="Settings › Appearance: the live preview of the picker with your browsers, and the six looks to choose from"/>
  </picture>
</p>

| Look | For | What it looks like |
| :-- | :-- | :-- |
| **TaBear** (the default) | Cards and bear | TaBear peeks over the picker, looks at the browser you point to and puts on a mask in private. Cards, three to a row |
| **Classic** | List | One row per destination, with the profile under the name. It shows nine rows and the rest scroll underneath |
| **Tiles** | Mosaic | A sheet of tiles that shows every profile at a glance. Handy when you have many |
| **Compact** | Icons only | The icons in a row, with the profile in a badge and TaBear peeking from behind; `←` `→` move between them |
| **Keys** | For the keyboard | One row per destination with its key drawn large in front; the foot says what each key does |
| **Text** | No icons | A line per browser, its name in bold and its profiles as words with their keys |

All of them answer to the same keys.

The page draws each look with your own browsers as you choose it. **Try the picker**, at the top, shows the real one over a sample link; it opens nothing. With one or two browsers, in the looks with cards, the empty spaces offer to add a browser or a profile.

On the same page you choose the **theme**, **high contrast** (bolder text, visible edges and an always opaque picker), the **text size**, the **font**, the **density** of rows or cards and **where the picker opens**. See [[Settings|Settings#appearance]].

The picker sits on the system's own material: **Acrylic** on Windows 11, **Liquid Glass** on macOS 26 and later, and **vibrancy** on earlier macOS. On Windows 10, on Linux, with *Reduce transparency* or with high contrast, it shows a solid sheet.

## Updates in the picker

When a new version is available, a strip appears at the top of the picker: *Version 2.x ready*, with **Update** and **Not now**. With the keyboard, **`↑`** from the first line of destinations reaches it, **`←`** **`→`** move between its buttons, **`Enter`** presses one and **`↓`** goes back. Pressing Update installs it and TaBear restarts on its own. More in [[Updates]].

## When something fails

If a browser won't start, a profile was deleted, or a rule can't be saved, the picker or the notice says so in plain words (*The browser would not start*, *The profile Work is no longer there*…) and the error is written to the local log, with personal details removed. See [[Troubleshooting]].
