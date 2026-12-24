# Privacy

**Everything stays on your computer.** TaBear has no account, no ads and no server that receives your data. Today it sends no usage statistics, and if that ever changes it will ask you first. The links you open never leave your machine. You don't have to take what it does today on trust: the code is [open](https://github.com/rgment-dev/LinkUnbound), and you can watch its network traffic yourself.

![Nothing leaves your computer: no accounts, no subscriptions, no telemetry](https://raw.githubusercontent.com/rgment-dev/LinkUnbound/main/resources/assets/store/screenshots/en/06-private.png)

This page is the short version. The full policy is [PRIVACY.md](https://github.com/rgment-dev/LinkUnbound/blob/main/PRIVACY.md) in the repository.

## What it keeps

| What | Where it's kept | Why |
| :-- | :-- | :-- |
| Your **rules** | `rules.json` | What each rule matches, its browser, its app if it has one, and whether it's private |
| Your **browsers** | `browsers.json` | Name, path, arguments, icon |
| Your **preferences** | `preferences.json` | Theme, language, shortcut, picker look… |
| **Icons** | `icons\` | Extracted from your browsers, to show them in the picker |
| The last **update check** | `update.json` | So it doesn't ask GitHub more than once a day |
| The **apps links came from** | `apps-seen.json` | Only which app, how many links and when the last one came, for the latest 50, to offer them when you write a rule. Never a link |
| A **log** | `tabear.log` | What failed and when TaBear started or updated, redacted (below) |

## What it never keeps

- **No history of links.** An address is held in memory while it's routed, and then forgotten. It reaches the disk only inside a rule you asked to remember for *that exact address*.
- **Nothing about the app a link came from**, beyond which one it is. To offer "everything from Slack", TaBear reads which app was in front when the link arrived: its name and identifier and, on Windows, the path of its program, never its windows, title or contents. That is what `apps-seen.json` keeps, and **Settings › Maintenance › Reset the configuration** deletes it.

> A rule for **This URL** keeps the whole address, query string included, because that's what it has to match. If a link carries a session or a reset token, choose the subdomain or the site instead.

## Where the files are

| System | Folder |
| :-- | :-- |
| Windows | `%USERPROFILE%\.tabear\` |
| macOS | `~/Library/Application Support/LinkUnbound/` |
| Linux | `~/.local/share/LinkUnbound/` (or under `$XDG_DATA_HOME` if you set it) |

Paste the path into the File Explorer address bar, or in Finder use **Go › Go to Folder…** (`⇧⌘G`). Every file is plain JSON or text: you can open and read them. On Windows, the files of the update check stay in `%LOCALAPPDATA%\LinkUnbound\`.

On a Mac, setting TaBear as the default also records which browser held that role before (only its identifier), so *Stop being the default browser* can give the links back to it. On Linux that browser stays listed behind TaBear in your system's `~/.config/mimeapps.list`, for the same reason.

## The network

TaBear makes one request on its own: reading the signed version number of the latest release. It asks your own source if you set one, then `www.tabear.app` and `rgment.dev` (on Cloudflare, which redirect to GitHub), then GitHub (`raw.githubusercontent.com`), and stops at the first that answers with a file that verifies. Each sees your IP address and the version of TaBear, nothing else. Whoever maintains TaBear sees how many version checks arrive, by version and country. It's read-only, gives up after five seconds a request, and fails silently. Details, your own source and how to turn it off are in [[Updates]].

The only other download is the installer of a new version, when you press **Update**, or on its own if you turned on **Install them on their own**, in **Settings › Application**. A Microsoft Store copy asks the Store instead, while Settings is open, and reads the feed above only when the Store's catalog can't be read.

## The log

When something fails (a browser won't start, a rule can't be saved), one line is written to `tabear.log`: the time, what failed and why. Before it's written:

- an address is cut to its scheme, host and port (`https://mail.google.com/…`);
- your user folder is written as `~`, and other user names in paths are replaced by `…`.

At about 1 MiB the file becomes `tabear.log.1`, which replaces the one before, and a new one starts. The log never leaves your computer unless you share it.

## The diagnostic report

**Save report…**, under **Settings › Maintenance › Show report**, writes a single plain text file in English, `tabear-report-<date>.txt`, and the message on screen says exactly where it was saved. It contains the version, your system, the registration status, your browsers' names, your preferences, your rules and the errors of the log. It does **not** contain the addresses you open. It isn't sent anywhere: you decide whether to attach it to an issue.

It does name the sites you have rules for and the apps they're tied to. Read it before posting it publicly.

## Links from other apps

An app that sends a link through `tabear://` gets nothing back: not which browser opened it, not whether a rule decided, not your rules. Only `http` and `https` links are accepted. See [[Links from other apps|Links-From-Other-Apps]].

## Removing everything

1. **Settings › Maintenance › Remove TaBear from Windows** (on a Mac and on Linux, *Stop being the default browser*), so links go back to another browser.
2. Uninstall: Windows Settings › Apps (`winget uninstall rgdevment.LinkUnbound`), drag `tabear.app` to the Trash (`brew uninstall --cask tabear`), or on Linux `sudo apt remove tabear` or `sudo dnf remove tabear`. On Windows, tick **Delete the application data** in the uninstaller: it does step 3 for you, unless a Microsoft Store copy that shares the folder is still installed.
3. Delete the data folder above and the settings window's own storage: `%LOCALAPPDATA%\dev.rgdevment.linkunbound\` on Windows, `~/.local/share/dev.rgdevment.linkunbound/` on Linux, and the folders named `dev.rgdevment.linkunbound` in `~/Library/WebKit/` and `~/Library/Caches/` on a Mac. On Windows, also `%LOCALAPPDATA%\LinkUnbound\`, and `%APPDATA%\LinkUnbound\` if a very old version left it.
4. On a Mac, optionally: `~/Library/Preferences/dev.rgdevment.linkunbound.plist`, and the login item under System Settings › General › Login Items.
5. On Linux, optionally: `~/.config/autostart/dev.rgdevment.linkunbound.desktop`, if you had turned on *Launch at system startup*.

After that, nothing of TaBear is left on your system.

**Settings › Maintenance › Reset the configuration** is the in-between option: it deletes every rule and browser, with the copies kept from earlier versions, without uninstalling.
