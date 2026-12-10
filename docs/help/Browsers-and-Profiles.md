# Browsers and profiles

## What tabear detects

On start, tabear asks the system which browsers are installed: the registry on Windows, Launch Services on a Mac and the desktop applications on Linux. Any browser the system knows about shows up, with its icon. Nothing has to be configured.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-browsers-en-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-browsers-en-light.png" alt="Settings › Browsers: Chrome, Edge and Firefox with their profiles and the picker layout"/>
  </picture>
</p>

It also reads each browser's **profiles**, with the names you gave them, on Windows, Mac and Linux:

| Family | Where they come from | What is read |
| :-- | :-- | :-- |
| **Chromium** (Chrome, Edge, Brave, Vivaldi, Opera, Arc, Chromium and others) | `Local State` | Name and folder; in Chrome, the color too and, if the profile signed in, the account picture |
| **Firefox** and its relatives (LibreWolf, Waterfox, Zen…) | `profiles.ini` and Firefox's new profile manager | Name and folder |
| **Safari** | — | A single destination: Safari doesn't let another app open a specific profile |

Where the browser gives no color, tabear assigns one you can change. The account's email and name are never read. Each channel reads its own profiles, so Chrome Beta doesn't offer Chrome's. A Chromium you added by hand (a portable copy, a Scoop install) lists its profiles too, read from its `--user-data-dir=` or from the data folder next to the program.

A profile you just created shows up the next time the picker opens: tabear notices that the profile file changed and reads it again.

## Settings › Browsers

Settings opens on this page. The list is in the picker's order: drag a browser, or use its arrows, to move it. Each row says how many profiles it shows in the picker (*2 of 3 profiles in the picker*), whether it can open a private window and, if you added it, *Added by you*.

At the top is the **Picker layout**:

- **Profiles of the same browser**: **Grouped** (each browser takes one spot, opens its default profile and offers the others beside it) or **Separate** (each profile takes its own spot). See [[The picker|The-Picker#grouped-profiles-and-n]].
- **Short names in the picker**: *Google Chrome* shows as *Chrome*, with the profile below. A name you write yourself is kept as is; in Settings you always see the full name.

**Show all** brings back to the picker everything you hid, and **Search again** reads the system again (below).

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-browser-en-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-browser-en-light.png" alt="Google Chrome's screen: its name in the picker, its four profiles with the default, the keys and the order, and «New profile»"/>
  </picture>
</p>

## A browser's screen

Open a browser to see its profiles and options. With each **profile** you can:

- **Move it up or down**: that's the order it takes in the picker.
- **Hide it** from the picker without deleting it. A profile you never use for links stops taking up a key.
- **Make it the default**: it's the one the browser opens when profiles are grouped. It carries the *Default* tag.
- **Change its color**, the one that tells it apart in the picker when it has no picture.
- **Give it its own key** (under *Edit*). Left empty, it uses the next one in line: `1`–`9`, then `Q W E R T Y`, `A S D F G H` and `Z X C V B N`. Two profiles can't share a key.

Under each profile you see its folder and where its color came from: *color from Chrome*, *account photo* or *color assigned by tabear*.

With the **browser** you can:

- **Hide it** from the picker, with all its profiles.
- **Duplicate it**, to have the same browser twice with different arguments, for example Chrome with `--new-window`.
- **Edit it**: name, arguments, private window argument, icon and key. A detected browser's executable path belongs to detection; a rescan would put it back.
- **Remove it**, only if you added it. Rules pointing at it are left without a destination and will ask you again.

A browser with a single profile shows in the picker with just its name.

## Creating a profile

tabear doesn't create profiles: the browser keeps them. In Chromium and Firefox, **New profile** opens a three-step guide whose button opens the browser's own profile manager. Create the profile there, with the name and color you like, and come back to the settings window: tabear reads the profiles again when it gets the focus back and marks the new ones with a *New* tag. They're already in the picker.

**Manage in …** opens that same manager to rename or delete profiles.

## Private windows

tabear knows the private-window switch each family expects:

| Family | Switch |
| :-- | :-- |
| Microsoft Edge | `-inprivate` |
| Firefox, LibreWolf, Waterfox, Zen | `-private-window` |
| Opera | `--private` |
| Chrome, Chromium, Brave, Vivaldi, Thorium, ungoogled-chromium, Arc | `--incognito` |

A browser it doesn't recognise gets **no** private window rather than a guessed one: a wrong switch isn't ignored (Chromium reads it as an address, Firefox opens an error page). You can give a custom browser its own switch.

## Adding a browser by hand

**Add a browser**, at the end of the list, asks for:

| Field | What to put |
| :-- | :-- |
| **Name** | How it appears in the picker |
| **Executable path** (Windows and Linux) / **Application path (.app)** (Mac) | The program to start, e.g. `C:\Tools\MyBrowser\browser.exe` or `/Applications/MyBrowser.app` |
| **Extra arguments** | What goes before the link. Quote any that contain spaces |
| **Private window argument** | `--incognito`, `-private-window`… Leave it empty for Chrome, Edge, Brave, Vivaldi, Opera or Firefox: it fills itself in. Without it, any other browser can't open privately from the picker |
| **Custom icon path** | Optional, an image file |
| **Key in the picker** | Optional; left empty, it uses the next one in line |

Useful for portable browsers, development builds or a browser the system doesn't register. The form includes sample arguments: `--profile-directory="Profile 1"` for a Chromium profile, `--user-data-dir=…` for a separate browser with its own history, or `-P "Work"` for a Firefox profile.

## Installed a new browser?

**Settings › Browsers › Search again** reads the system again and says how many are new and how many are gone. What you hid stays hidden; to see it again, use **Show all**. The names, arguments, icons, colors and order you gave them are kept, and so are the browsers you added by hand.

## If a profile disappears

If you delete a profile a rule points at, the rule is flagged in **Settings › Rules** and the next link it covered asks you again which browser to open it in. Opening a deleted profile never brings it back. Change or remove the rule in **Settings › Rules**.
