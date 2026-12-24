# Troubleshooting

## Links still open in my old browser

TaBear isn't the default browser yet, or something took the role back.

1. Open **Settings › Defaults**. If it doesn't say *TaBear receives all your links*, the *What opens each type today* list shows which app kept each one; follow [[First steps|First-Steps]].
2. If it says **TaBear is not receiving links**, the reason and the button that fixes it are right there (usually **Repair**). See [[Settings|Settings#when-links-arent-arriving]].
3. Some browsers ask to become the default again after an update. If you said yes, choose TaBear again.

## Teams or Outlook open Edge

Both have a setting of their own that decides where their links go, and that's the first thing to change:

- **Teams:** *Settings › Files and links › Link open preference*: choose the default browser.
- **Classic Outlook:** *File › Options › Advanced › Open hyperlinks from Outlook in*: choose *Default Browser*.

Microsoft moves these menus around; if they're not there, look for «link open preference» or «hyperlinks».

What's left after that is a channel some Microsoft apps (and Windows widgets and search) use to send links **straight to Edge**, skipping the default browser. Windows 11 no longer lets another application stand in the middle of it, so no browser picker can intercept those. When such a link arrives wrapped in a SafeLink, TaBear unwraps it; the rest is Microsoft's to change.

## The picker doesn't appear, nothing happens

- **TaBear isn't running.** Look for its icon in the tray (behind the `^` arrow on Windows) or the menu bar. If it isn't there, open TaBear from the Start menu, Applications or your Linux app list.
- **There's a rule for that link.** It opened straight away in a browser that may be behind other windows. With the notice turned on you'll see *A rule decided for …*; check **Settings › Rules**.
- **On a Mac, it's running from the disk image.** Move it to Applications and open it from there.

## I don't see the tray icon (Windows)

It's in the hidden icons, behind the `^` at the right of the taskbar. Windows keeps every new app there until you drag it onto the bar, or turn it on under Windows Settings › Personalization › Taskbar › Other system tray icons.

Closing the settings window never stops TaBear; only **Exit** in the tray menu does.

## A browser isn't in the picker

1. **Settings › Browsers › Search again.** Useful if you installed it after TaBear.
2. Check it isn't **hidden**, or use **Show all** to bring back to the picker everything you hid.
3. If the system doesn't register it (portable browsers, development builds), **Add a browser** by hand. See [[Browsers and profiles|Browsers-and-Profiles]].

If a well-known browser isn't detected, [open an issue](https://github.com/rgment-dev/LinkUnbound/issues/new) with its name and version.

## A profile is missing, or wrong

Profiles are detected for Chromium-based browsers and for Firefox and its relatives. A new profile shows up the next time the picker opens; if not, open the browser under **Settings › Browsers** and check the profile isn't hidden, or use **Search again**. To create one, use **New profile**, which opens the browser's own profile manager. Safari always shows as a single destination. See [[Browsers and profiles|Browsers-and-Profiles#creating-a-profile]].

## A rule isn't doing what I expected

Remember the order (more in [[Rules]]):

1. A rule **from an app** wins over any address rule.
2. Then the most precise: **exact URL**, then **subdomain**, then **site**.

So if `docs.google.com` opens in Brave when you expected Chrome, check whether you clicked it in an app that has a *From* rule. The notice (*A rule decided for …*) names the rule that decided each time; turn it on under **Settings › Application** if it's off.

**Undo** on that notice deletes the rule that decided.

## A browser won't open in private

Either it has no private mode, or TaBear doesn't know its switch. For a custom browser, set the **Private window argument** under **Settings › Browsers**: open the browser and then its **Advanced options**.

## Messages you might see

| Message | What it means |
| :-- | :-- |
| *The browser would not start* | The program failed to launch. Check its path in **Settings › Browsers** |
| *That browser is no longer configured* | A rule points to a browser that was removed. Change the rule |
| *The profile … is no longer there* | The profile was deleted in its browser. Fix the rule in **Settings › Rules**, which flags it |
| *Your rules could not be read* | `rules.json` is damaged. Links will ask until it's fixed; see below |
| *The rule could not be saved* | The data folder couldn't be written. Check the disk isn't full and the folder is yours |
| *No browser to offer. Add one in Settings.* | Every browser is hidden or none was detected |

If `rules.json` is damaged, close TaBear, open the file in a text editor and look for the problem (or restore a backup), or use **Settings › Maintenance › Reset the configuration** to start fresh. A `preferences.json` that can't be read is moved aside as `preferences.unread.json` and defaults are used.

## Windows shows warnings when installing

The installer from GitHub is signed with a self-signed certificate. Choose **Keep** in the browser and **More info › Run anyway** in SmartScreen. It only happens once. To avoid it, install from the [Microsoft Store](https://apps.microsoft.com/detail/9N9F7C8Q43KC). See [[Installation]].

## Linux

### The shortcut stopped opening TaBear

On Wayland the shortcut is held by your desktop's portal, not by TaBear. When the portal restarts (after a system update, for instance), the shortcut it held goes with it. TaBear asks for it again as soon as the portal is back; if that doesn't work, **Settings › Application** says *The shortcut got disconnected and no longer opens TaBear*: press **Reconnect**, and your desktop may ask you to confirm it again.

If the portal itself is stuck, restarting it and then pressing **Reconnect** is usually enough:

```bash
systemctl --user restart xdg-desktop-portal
```

### There's no shortcut on Ubuntu 24.04

GNOME 46 doesn't offer global shortcuts to apps, and TaBear won't get around Wayland to grab one. **Settings › Application** says so and offers **Copy the command**: create a shortcut in **Settings › Keyboard › Custom shortcuts** with the command `linkunbound-shell`. Running it while TaBear is already running opens the settings window.

### The shortcut shows a notification instead of the settings

If the settings window is already open behind other windows, Wayland doesn't let an app jump to the front on its own. On GNOME 46 and 48 and on KDE Plasma, TaBear then shows a notification, *The TaBear settings are already open*: click it to bring them to the front.

### The settings window is black or blank

This happens with NVIDIA's own driver and WebKitGTK. TaBear already avoids the usual culprit when it sees that driver, and if the window still fails three times in two minutes it switches to a safe mode on its own and keeps it until the next version. If it still comes up black, force the safe mode: close the settings window, choose **Exit** in the tray menu, and make sure neither part is left running (`pkill -f linkunbound-settings; pkill -f linkunbound-shell`). Then start TaBear from a terminal with:

```bash
LINKUNBOUND_SAFE_GRAPHICS=1 linkunbound-shell &
```

If that fixes it, keep it for every session by adding the line `LINKUNBOUND_SAFE_GRAPHICS=1` to `~/.config/environment.d/tabear.conf` and signing in again. `LINKUNBOUND_SAFE_GRAPHICS=0` turns every graphics adjustment off.

### I don't see the tray icon (Linux)

The icon is a StatusNotifierItem. KDE Plasma shows it, and on GNOME it needs the AppIndicator extension: Ubuntu brings it turned on; on Debian or Fedora with GNOME install `gnome-shell-extension-appindicator` and turn it on under Extensions. Without it TaBear still receives links, and opening it from the app list brings up the settings window.

### X11 and Wayland behave differently

TaBear works on both, but Wayland lets an app know less about the rest of the screen, and TaBear doesn't go around it:

| | Wayland | X11 |
| :-- | :-- | :-- |
| Where the picker opens | In the middle of the screen | Next to the pointer, or in the middle if you choose so |
| The global shortcut | Through the desktop's portal, which asks you to confirm it | Straight away, without asking |
| Bringing the settings to the front | Sometimes through a notification (see above) | Straight away |

To see which one you're using, run `echo $XDG_SESSION_TYPE`. Where your distribution still offers an X11 session (Ubuntu 24.04, for example), you pick it on the sign-in screen, from the gear button; GNOME 49 and newer only run Wayland.

## Putting together a report

1. Open **Settings › Maintenance › If something goes wrong** and press **Show report**.
2. **Save report…**, inside the report, writes one plain text file, in English, with TaBear's version, your system, the registration status, your browsers, preferences, rules and the recent errors. **It doesn't contain the addresses you visit.** The message on screen says where it was saved. If you'd rather paste it, use **Copy report**.
3. Read it: it's plain text. It names the sites you have rules for; remove anything you'd rather not share.
4. [Open an issue](https://github.com/rgment-dev/LinkUnbound/issues/new) and attach it.

In the issue, tell us:

- your system and its version (on Linux, also the desktop and whether it's Wayland or X11);
- the TaBear version (in **Settings › About**) and where you installed it from (Store, winget, GitHub, Homebrew, `.deb` or `.rpm`);
- what you did, what you expected, and what happened instead;
- the app the link came from, and the browser you expected.

For security problems, don't open a public issue: see [SECURITY.md](https://github.com/rgment-dev/LinkUnbound/blob/main/SECURITY.md).
