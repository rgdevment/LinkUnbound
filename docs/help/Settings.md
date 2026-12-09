# Settings

Open the settings window by double-clicking the tray (or menu bar) icon, with **right-click › Settings**, or with the global shortcut **`Alt+Shift+L`**. On Linux, a click on the tray icon is enough, and opening tabear from the app list does the same. It has six pages.

![The tabear settings window](https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-en.png)

Closing the window doesn't stop tabear: the resident keeps receiving links.

## Links

Whether the system is sending links to tabear, and the buttons to make it so.

- **Default browser**: *tabear receives the links of this computer*, or *Windows (macOS) is not sending links here yet* (on Linux, *The system is not sending links here yet*). On Windows it also counts the associations it holds (*7 of 9 associations*: `http`, `https`, `.html`, `.pdf`…).
- **Offer itself as a browser** (Windows): whether tabear appears in the Windows list of browsers you can choose from. On Linux, where tabear is always in that list, the same switch makes it the default for your account, and turning it off gives the links back to the browser that had them.
- **Choose tabear in Windows › Open Settings** (Windows), **Set as the default browser › Set** (Mac) or **Pick it in your system settings › Open Settings** (Linux). On Linux tabear takes the role for your account with `xdg-settings` and `xdg-mime` (`http`, `https`, `.html`, `.xhtml`), remembers the browser that had it, and opens the desktop's Default Applications so you can check it. See [[First steps|First-Steps]].
- **Why Teams and Outlook open Edge**: an explanation that appears on Windows, which you can dismiss. See [[Troubleshooting|Troubleshooting#teams-or-outlook-open-edge]].

### When links aren't arriving

If something is wrong with the registration, the page opens with **tabear is not receiving links** and the reason, with the button that fixes it:

| Reason | What to do |
| :-- | :-- |
| *The registration points at another copy of tabear* | **Repair**: it points the system at this copy |
| *The registration points at the settings window, which cannot open a link* | **Repair** |
| *The program that opens links is missing* | The install is incomplete: **Download again** and reinstall |
| *You are running tabear from the disk image or from a quarantined copy* (Mac) | Drag it to Applications and open it from there |
| *You are running a copy that was not installed from a package* (Linux) | Install the `.deb` or `.rpm` package: the system only sends links to the installed copy. See [Installation](Installation#linux-beta) |
| *You are running a freshly built copy* (developers) | **Register this copy anyway**, knowing that links stop opening if the folder is moved or cleaned |

On a Mac, if LinkUnbound 1.x is still installed, this page offers **Remove the older version** too. See [[Coming from 1.x|Coming-From-1.x]].

## Rules

Every rule, the browser it opens, and **Add a rule**. Everything about them is in [[Rules]].

## Browsers

Detected browsers and the ones you added; order, hide, duplicate, edit, add, and **Look for browsers again**. See [[Browsers and profiles|Browsers-and-Profiles]].

## Application

| Section | Setting | Options |
| :-- | :-- | :-- |
| Appearance | **Theme** | Automatic (follows the system), Light, Dark |
| | **Language** | Automatic, English, Spanish |
| | **Picker** | tabear, Classic, Tiles or Compact, with a Preview. See [[The picker|The-Picker#four-looks]] |
| Startup | **Launch at system startup** | The first link of each session opens instantly. On Windows it can also be turned off in Windows Settings › Apps › Startup; on a Mac, in System Settings › General › Login Items. On Linux it goes through your desktop's Background portal where it offers one, which may ask you to confirm, or else through an entry in `~/.config/autostart/`; your desktop's startup applications list it |
| Quick access | **Shortcut to open settings** | Press the button, then the combination you want. *Disabled* removes it. If another app already uses it, it says so. On Linux with Wayland your desktop holds it and asks you to confirm it, and the page shows the combination it kept. See [Troubleshooting](Troubleshooting#linux) |
| Updates | **Look for new versions in the background** | Every six hours, without opening this window. See [[Updates]] |
| When a rule decides | **Warn when a rule opens without asking** | The brief notice with *Undo*. See [[Rules|Rules#when-a-rule-decides]] |

The automatic language is Spanish if your system is in any Spanish, and English otherwise.

## Maintenance

The two actions that destroy something, each with a confirmation:

- **Reset the configuration**: deletes every rule and every browser, including the ones you added, then looks for browsers again. It can't be undone.
- **Remove tabear from Windows**: it stops offering itself as a browser; you may have to choose another default in Windows Settings. On a Mac it's **Stop being the default browser**: links go back to the browser that had them before (Safari if none is remembered), after macOS asks you to confirm. On Linux it's **Stop being the default browser** too: links go back to the browser that had them before.

## About

- The **version**, and the **update** when there is one: *Version 2.x is available*, **Update**, or **Check now**. See [[Updates]].
- **Get release candidates**: earlier versions, less tested. You can go back to stable whenever you like.
- **If something goes wrong › Save report…**: the diagnostic report. See [[Troubleshooting|Troubleshooting#putting-together-a-report]].
- **Third-party notices** and **Licence texts**: the licences of everything tabear includes, readable without a connection.
- Links to the source code, to report a problem, the privacy policy, and ways to support the project.
