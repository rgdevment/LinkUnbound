# The picker

The picker is the small window that appears when a link has no [[rule|Rules]]: next to your pointer, or in the middle of the screen if you prefer (always in the middle on Wayland). It's built to be answered in one keystroke and then get out of the way.

<!-- SCREENSHOT: picker-tabear — the picker in the Tabear look, with grouped profiles and «+N», for a link that came from Slack (replaces 02-tiles.png) -->
<p align="center">
  <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/store/screenshots/en/02-tiles.png" alt="The picker for a GitHub link that came from Slack"/>
</p>

## What it shows

- **The address**, already unwrapped if it came inside a SafeLink. If the destination can only be known once it's opened, it says *Wrapped link: the real destination is known once it opens*.
- **Where it came from**: *From Slack*, *From Outlook*… The app that was in front when you clicked.
- **Your browsers and their profiles**, each with its key. With short names, *Google Chrome* shows as *Chrome* and the profile goes below.

## Opening the link

| Action | What it does |
| :-- | :-- |
| Click a browser or a profile, or press its **key** | Opens the link there |
| **`↑`** **`↓`**, then **`Enter`** | Moves between destinations and opens the one chosen. In Tabear and Tiles they jump from one row of cards to the next |
| **`←`** **`→`** | In Tabear, Tiles and Compact they move between destinations, profiles included; in the other looks they change the reach |
| Hold **`Shift`** while choosing | Opens it in a **private window** |
| **`Ctrl+P`** (`⌘P` on a Mac), or the **Private** pill | Pins the private window, so you don't have to hold Shift |
| **`Ctrl+C`** (`⌘C`), or *Copy the address* | Copies the link and opens nothing |
| **`Esc`**, or click outside | Closes a «+N» list if one is open; otherwise puts the picker away without opening anything |

### The keys

Every destination has its key: first `1`–`9`, then `Q W E R T Y`, `A S D F G H` and `Z X C V B N`. The keys follow the order of **Settings › Browsers**, and each profile can have its own on its browser's screen. A profile's key is the same in every look, grouped or not.

A browser without a private mode (or a custom one without its *private window argument*) can't be opened privately; tabear won't guess the switch, because a wrong one makes some browsers open an error page.

## Remembering the choice: reaches

Above the browsers there's a row of **reaches**. The one selected decides what happens *after* the link opens:

| Reach | Remembers | Example |
| :-- | :-- | :-- |
| **Just this time** (default) | Nothing | — |
| **This URL** | This exact address, query included | `https://docs.google.com/document/d/abc` |
| **Subdomain** | Every link on this host | `docs.google.com` |
| **The whole site** | The site and all its subdomains | `google.com`, which covers `mail.`, `drive.`, `docs.`… |
| **From Slack** (the app's name) | Every link that app sends, whatever the address | Everything from Slack |

The row shows *Just this time*, *The whole site*, *This URL* and *Subdomain*; **More** holds the one for the app the link came from. Move between reaches with **`Tab`** and **`Shift+Tab`** (or with **`←`** **`→`** where they don't move between destinations), or click them, *then* pick the browser. The label changes to say what you're about to do: *Remember the whole site*, *Remember from Slack*…

If you also had **Private** on, the rule opens privately every time.

> **Careful with *This URL*.** It keeps the whole address. If the link carries a session or a password-reset token, choose the subdomain or the site instead.

How rules compete and how to change them later is in [[Rules]].

## Grouped profiles and «+N»

With **Settings › Browsers › Profiles of the same browser › Grouped**, each browser takes a single spot: choosing it opens its default profile, and the other profiles sit beside it, each with its key. When they don't all fit, the last spot says **«+N»** (*+3 more profiles*): click it to see the rest. With **Separate**, each profile takes its own spot.

Keys and Compact always show each profile on its own, because in them each profile is a key or an icon of its own. A browser with a single profile shows just its name.

<!-- SCREENSHOT: picker-grouped — the same link with profiles grouped and separate, side by side -->

## Seven looks

Under **Settings › Appearance › Picker › Look**:

| Look | For | What it looks like |
| :-- | :-- | :-- |
| **Tabear** (the default) | Cards and bear | tabear peeks over the picker, looks at the browser you point to and puts on a mask in private. Cards, three to a row |
| **Classic** | List | One row per destination, with the profile under the name. It shows nine rows and the rest scroll underneath |
| **Tiles** | Mosaic | A sheet of tiles that shows every profile at a glance. Handy when you have many |
| **Compact** | Icons only | The icons in a row, with the profile in a badge and tabear peeking from behind; `←` `→` move between them |
| **Keys** | For the keyboard | One row per destination with its key drawn large in front; the foot says what each key does |
| **Orbit** | For the mouse | A disk centered on the pointer, with the browsers on the ring and their profiles around them |
| **Text** | No icons | A line per browser, its name in bold and its profiles as words with their keys |

All of them answer to the same keys.

**Orbit** shows up to nine destinations. With more, that link is drawn as Tabear and the next one goes back to Orbit: the look you chose stays. Orbit always opens over the pointer, even if you chose *Centered*.

<!-- SCREENSHOT: looks — the seven looks with the same link: Tabear, Classic, Tiles, Compact, Keys, Orbit and Text -->

**Preview**, next to the looks, shows the picker over a sample link so you can try a look before keeping it; it opens nothing. With one or two browsers, the empty spaces offer to add a browser or a profile.

On the same page you choose the **theme**, **high contrast** (bolder text, visible edges and an always opaque picker), the **text size**, the **font**, the **density** of rows or cards and **where the picker opens**. See [[Settings|Settings#appearance]].

The picker sits on the system's own material: **Acrylic** on Windows 11, **Liquid Glass** on macOS 26 and later, and **vibrancy** on earlier macOS. On Windows 10, on Linux, with *Reduce transparency* or with high contrast, it shows a solid sheet.

## Updates in the picker

When a new version is available, a strip appears at the top of the picker: *Version 2.x ready*, with **Update** and **Not now**. Pressing Update installs it and tabear restarts on its own. More in [[Updates]].

## When something fails

If a browser won't start, a profile was deleted, or a rule can't be saved, the picker or the notice says so in plain words (*The browser would not start*, *The profile Work is no longer there*…) and the error is written to the local log, with personal details removed. See [[Troubleshooting]].
