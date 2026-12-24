# Browsers and profiles

## What TaBear detects

On start, TaBear asks the system which browsers are installed: the registry on Windows, Launch Services on a Mac and the desktop applications on Linux. Any browser the system knows about shows up, with its icon. Nothing has to be configured.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgment-dev/LinkUnbound/main/resources/assets/screenshots/settings-browsers-en-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgment-dev/LinkUnbound/main/resources/assets/screenshots/settings-browsers-en-light.png" alt="Settings › Browsers: Chrome, Edge and Firefox in the picker's order, each with its handle, its profiles and keys, and its switch"/>
  </picture>
</p>

It also reads each browser's **profiles**, with the names you gave them, on Windows, Mac and Linux:

| Family | Where they come from | What is read |
| :-- | :-- | :-- |
| **Chromium** (Chrome, Edge, Brave, Vivaldi, Opera, Chromium and others) | `Local State` | Name and folder; in Chrome, the color too and, if the profile signed in, the account picture |
| **Firefox** and its relatives (LibreWolf, Waterfox, Zen…) | `profiles.ini` and Firefox's new profile manager | Name and folder |
| **Safari** | — | A single destination: Safari doesn't let another app open a specific profile |
| **Arc** | — | A single destination: its profiles aren't read |

Where the browser gives no color, TaBear assigns one you can change. The account's email and name are never read. Each channel reads its own profiles, so Chrome Beta doesn't offer Chrome's. A Chromium you added by hand (a portable copy, a Scoop install) lists its profiles too, read from its `--user-data-dir=` or from the data folder next to the program.

A profile you just created shows up the next time the picker opens: TaBear notices that the profile file changed and reads it again.

## Settings › Browsers

Settings opens on this page. The list is in the picker's order: drag a browser by its handle to move it, press **`↑`** **`↓`** on the handle, or click it and choose **Move up** or **Move down**. Each row says how many profiles it has and their keys (*4 profiles · keys 1 to 4*) or how many it shows (*2 of 3 profiles*), and, when it applies, *no private window* or *Added by you*. Its switch shows it in the picker or hides it.

Beside the list you choose how the profiles of the same browser are shown:

- **Grouped**: each browser takes one spot, opens its default profile and offers the others beside it. See [[The picker|The-Picker#grouped-profiles-and-n]].
- **Separate**: each profile takes its own spot.

The picker uses short names: *Google Chrome* shows as *Chrome*. In Settings you always see the full name, and on each browser's screen you can write another for the picker. **See in the picker**, below the list, shows how it all looks.

**Show all**, when something is hidden, brings it back to the picker, and **Search again** reads the system again (below).

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgment-dev/LinkUnbound/main/resources/assets/screenshots/settings-browser-en-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgment-dev/LinkUnbound/main/resources/assets/screenshots/settings-browser-en-light.png" alt="Google Chrome's screen: its switch and its name in the picker, its four profiles with their handles, the default and the keys, «New profile» and the advanced options"/>
  </picture>
</p>

## A browser's screen

Open a browser to see its profiles and options. With each **profile** you can:

- **Move it up or down** with its handle, as in the list of browsers: that's the order it takes in the picker.
- **Hide it** from the picker with its switch, without deleting it. A profile you never use for links stops taking up a key.
- **Make it the default** from its handle's menu, with **Make default**: it's the one the browser opens when profiles are grouped. It carries the *Default* tag.
- **Change its color** by clicking its circle. It's the one that tells it apart in the picker when it has no picture.
- **Give it its own key**, in the box on its row. Left empty, it uses the next one in line: `1`–`9`, then `Q W E R T Y`, `A S D F G H` and `Z X C V B N`. Two profiles can't share a key.

Under each profile you see its folder, and pointing at it tells you where its color came from: *color from Chrome*, *account photo* or *color assigned by TaBear*.

With the **browser** you can:

- **Hide it** from the picker, with all its profiles, using the switch beside its name.
- **Change its name in the picker**.
- **Give it a key**, if it has no profiles.
- Open **Advanced options** to change its path, extra arguments, private window argument and icon. A detected browser's executable path belongs to detection; a rescan would put it back.
- **Duplicate it**, there too, to have the same browser twice with different arguments, for example Chrome with `--new-window`.
- **Remove it**, only if you added it. Rules pointing at it are left without a destination and will ask you again.

A browser with a single profile shows in the picker with just its name.

## Creating a profile

TaBear doesn't create profiles: the browser keeps them. In Chromium and Firefox, **New profile** opens a three-step guide whose button opens the browser's own profile manager. Create the profile there, with the name and color you like, and come back to the settings window: TaBear reads the profiles again when it gets the focus back and marks the new ones with a *New* tag. They're already in the picker.

**Manage in …** opens that same manager to rename or delete profiles.

## Private windows

TaBear knows the private-window switch each family expects:

| Family | Switch |
| :-- | :-- |
| Microsoft Edge | `-inprivate` |
| Firefox, LibreWolf, Waterfox, Zen | `-private-window` |
| Opera | `--private` |
| Chrome, Chromium, Brave, Vivaldi, Thorium, ungoogled-chromium, and Arc on Windows | `--incognito` |

A browser it doesn't recognise gets **no** private window rather than a guessed one: a wrong switch isn't ignored (Chromium reads it as an address, Firefox opens an error page). You can give a custom browser its own switch.

On Mac, Arc gets no private window: TaBear can only hand it the link.

## Adding a browser by hand

**Add a browser**, at the top of the page, asks for:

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
