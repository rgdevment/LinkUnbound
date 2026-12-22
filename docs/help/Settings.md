# Settings

Open the settings window by double-clicking the tray (or menu bar) icon, with **right-click › Settings**, or with the global shortcut **`Alt+Shift+L`**. On Linux, a click on the tray icon is enough, and opening TaBear from the app list does the same. It has six pages plus **About**, at the foot of the sidebar, and it opens on **Browsers**.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-browsers-en-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-browsers-en-light.png" alt="The settings window on the Browsers page"/>
  </picture>
</p>

Closing the window doesn't stop TaBear: the resident keeps receiving links.

## Browsers

Detected browsers and the ones you added, in the picker's order; the picker layout (profiles grouped or separate, short names), a screen per browser with its profiles, colors, default and keys, **New profile**, **Add a browser**, **Show all** and **Search again**. See [[Browsers and profiles|Browsers-and-Profiles]].

## Rules

Every rule, the browser it opens, and **Add a rule**. Everything about them is in [[Rules]].

## Defaults

Whether the system is sending links to TaBear, type by type, and the buttons to make it so.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-defaults-en-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-defaults-en-light.png" alt="Settings › Defaults on Windows: the status on top, the three steps and what opens each type today"/>
  </picture>
</p>

- **At the top, the state**: *TaBear receives all your links*, or how many types it receives and how many are missing. Links (`http`, `https`) and web pages (`.html`, `.xhtml` and, on Windows, `.htm` too) are what counts.
- **The button to choose TaBear**, with its three steps:
    - **Windows**: **Open TaBear in Windows Settings** opens TaBear's page under Settings › Apps › Default apps, not the general list. There you press *Set default*, a Windows button, and when you come back TaBear checks each type.
    - **Mac**: **Use TaBear for everything**. macOS asks only once whether you change the browser: choose *Use TaBear*. The `.html` and `.xhtml` files are set without asking.
    - **Linux**: **Set everything now** sets it at once in your default applications (`mimeapps.list`), with no dialogs.
- **Check now**, once it receives everything, looks at each type again.
- **What opens each type today**: a row per type (`http`, `.html`, `.svg`, `.pdf`…) with the app that opens it today, or *TaBear asks you*. The ones that don't count for receiving links are marked *optional*. **Change in Windows** brings that type to TaBear; on Mac and Linux, **Set** sits next to links and web pages, and the optional ones are chosen in the system. On Linux each type can also be given back on its own, and if another program changes it later, here you see who has it.
- **In the picker, also** (Windows): under each file type, the apps Windows offers for it. The ones you mark show up in TaBear's picker next to your browsers when you open a file of that type; the row above still says what the system opens it with. None show up until you mark them.
- Mail (`mailto`) stays out: TaBear chooses a browser, not a mail client.
- **Teams and Outlook** (Windows): some Microsoft apps open Edge without going through the default. It is changed in the app itself: Settings › Files and links › Default browser. **How** explains why. See [[Troubleshooting|Troubleshooting#teams-or-outlook-open-edge]].
- **Stop being the default browser** (Mac and Linux, when TaBear holds any type): links go back to the browser that had them.

### When links aren't arriving

If something is wrong with the registration, the page opens with **TaBear is not receiving links** and the reason, with the button that fixes it:

| Reason | What to do |
| :-- | :-- |
| *The registration points at another copy of TaBear* | **Repair**: it points the system at this copy |
| *The registration points at the settings window, which cannot open a link* | **Repair** |
| *The program that opens links is missing* | The install is incomplete: **Download again** and reinstall |
| *You are running TaBear from the disk image or from a quarantined copy* (Mac) | Drag it to Applications and open it from there |
| *You are running a copy that was not installed from a package* (Linux) | Install the `.deb` or `.rpm` package: the system only sends links to the installed copy. See [Installation](Installation#linux-beta) |
| *You are running a freshly built copy* (developers) | **Register this copy anyway**, knowing that links stop opening if the folder is moved or cleaned |

On a Mac, if LinkUnbound 1.x is still installed, this page offers **Remove the older version** too. See [[Coming from 1.x|Coming-From-1.x]].

## Appearance

| Section | Setting | Options |
| :-- | :-- | :-- |
| Theme | **Theme** | Automatic (follows the system), Light, Dark |
| | **High contrast** | Bolder text, visible edges and an always opaque picker |
| Text | **Text size** | Small, Normal or Large, in the picker and in Settings |
| | **Font** | The system's or any installed on this computer |
| Picker | **Look** | TaBear, Classic, Tiles, Compact, Keys or Text, with a Preview. See [[The picker|The-Picker#six-looks]] |
| | **Density** | Compact, Normal or Comfortable: how tall each row or card is. Compact doesn't use it |
| | **Where it opens** | By the pointer or Centered, on the screen the pointer is on. On Wayland the desktop decides, so the choice is turned off |

**Reset the appearance** puts everything back to the defaults.

## Application

| Section | Setting | Options |
| :-- | :-- | :-- |
| Language | **App language** | Automatic, English, Spanish |
| Startup | **Launch at system startup** | The first link of each session opens instantly. On Windows it can also be turned off in Windows Settings › Apps › Startup; on a Mac, in System Settings › General › Login Items. On Linux it goes through your desktop's Background portal where it offers one, which may ask you to confirm, or else through an entry in `~/.config/autostart/`; your desktop's startup applications list it |
| Quick access | **Shortcut to open settings** | Press the button, then the combination you want. *Disabled* removes it. If another app already uses it, it says so. On Linux with Wayland your desktop holds it and asks you to confirm it, and the page shows the combination it kept. See [Troubleshooting](Troubleshooting#linux) |
| Updates | **Look for new versions in the background** | Every six hours, without opening this window. See [[Updates]] |
| | **Install updates on their own** | On a copy that updates itself: while the picker is out of sight; TaBear restarts on its own. Needs the background check |
| When a rule decides | **Warn when a rule opens without asking** | The brief notice with *Undo*. See [[Rules|Rules#when-a-rule-decides]] |

The automatic language is Spanish if your system is in any Spanish, and English otherwise.

## Maintenance

The two actions that destroy something, each with a confirmation:

- **Reset the configuration**: deletes every rule and every browser, including the ones you added and the copies kept from earlier versions, then looks for browsers again. It can't be undone.
- **Remove TaBear from Windows**: it stops offering itself as a browser; you may have to choose another default in Windows Settings. On a Mac it's **Stop being the default browser**: links go back to the browser that had them before (Safari if none is remembered), after macOS asks you to confirm. On Linux it's **Stop being the default browser** too: links go back to the browser that had them before.

## About

- The **version**, and the **update** when there is one: *Version 2.x is available*, **Update**, or **Check now**. See [[Updates]].
- **Get release candidates**: earlier versions, less tested. You can go back to stable whenever you like.
- **If something goes wrong › Save report…**: the diagnostic report. See [[Troubleshooting|Troubleshooting#putting-together-a-report]].
- **Third-party notices** and **Licence texts**: the licences of everything TaBear includes, readable without a connection.
- Links to the source code, to report a problem, the privacy policy, and ways to support the project.
