# Privacy

**Everything stays on your computer.** TaBear has no account, no server, no telemetry, no analytics and no ads. The links you open never leave your machine. This isn't a promise you have to trust: the code is [open](https://github.com/rgdevment/LinkUnbound), and you can watch its network traffic yourself.

![Nothing leaves your computer: no accounts, no subscriptions, no telemetry](https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/store/screenshots/en/06-private.png)

This page is the short version. The full policy is [PRIVACY.md](https://github.com/rgdevment/LinkUnbound/blob/main/PRIVACY.md) in the repository.

## What it keeps

| What | Where it's kept | Why |
| :-- | :-- | :-- |
| Your **rules** | `rules.json` | What each rule matches, its browser, its app if it has one, and whether it's private |
| Your **browsers** | `browsers.json` | Name, path, arguments, icon |
| Your **preferences** | `preferences.json` | Theme, language, shortcut, picker look… |
| **Icons** | `icons\` | Extracted from your browsers, to show them in the picker |
| The last **update check** | `update.json` | So it doesn't ask GitHub more than once a day |
| An **error log** | `errors.log` | Only the latest 200 lines, redacted (below) |

## What it never keeps

- **No history of links.** An address is held in memory while it's routed, and then forgotten. It reaches the disk only inside a rule you asked to remember for *that exact address*.
- **Nothing about the app a link came from**, beyond its name. To offer "everything from Slack", TaBear reads which app was in front when the link arrived: its name and identifier, never its windows, title or contents. It's written to disk only when you save a rule for that app.

> A rule for **This URL** keeps the whole address, query string included, because that's what it has to match. If a link carries a session or a reset token, choose the subdomain or the site instead.

## Where the files are

| System | Folder |
| :-- | :-- |
| Windows | `%LOCALAPPDATA%\LinkUnbound\` |
| macOS | `~/Library/Application Support/LinkUnbound/` |
| Linux | `~/.local/share/LinkUnbound/` (or under `$XDG_DATA_HOME` if you set it) |

Paste the path into the File Explorer address bar, or in Finder use **Go › Go to Folder…** (`⇧⌘G`). Every file is plain JSON or text: you can open and read them.

On a Mac, setting TaBear as the default also records which browser held that role before (only its identifier), so *Stop being the default browser* can give the links back to it. On Linux that browser stays listed behind TaBear in your system's `~/.config/mimeapps.list`, for the same reason.

## The network

TaBear makes one request on its own: reading the signed version number of the latest release. It asks your own source if you set one, then `www.tabear.app` and `rgment.dev` (on Cloudflare, which redirect to GitHub), then GitHub (`raw.githubusercontent.com`), and stops at the first that answers with a file that verifies. Each sees your IP address and the version of TaBear, nothing else. It's read-only, gives up after five seconds a request, and fails silently. Details, your own source and how to turn it off are in [[Updates]].

The only other download is the installer of a new version, and only when you press **Update**. A Microsoft Store copy doesn't do either: it asks the Store.

## The error log

When something fails (a browser won't start, a rule can't be saved), one line is written to `errors.log`: the time, what failed and why. Before it's written:

- an address is cut to its scheme, host and port (`https://mail.google.com/…`);
- your user folder is written as `~`, and other user names in paths are replaced by `…`.

Only the latest 200 lines are kept. The log never leaves your computer unless you share it.

## The diagnostic report

**Settings › About › Save report…** writes a single Markdown file, `tabear-diagnostics.md` (`tabear-diagnostico.md` in Spanish), and the message on screen says exactly where it was saved. It contains the version, your system, the registration status, your browsers' names, your preferences, your rules and the error log. It does **not** contain the addresses you open. It isn't sent anywhere: you decide whether to attach it to an issue.

It does name the sites you have rules for and the apps they're tied to. Read it before posting it publicly.

## Links from other apps

An app that sends a link through `linkunbound://` gets nothing back: not which browser opened it, not whether a rule decided, not your rules. Only `http` and `https` links are accepted. See [[Links from other apps|Links-From-Other-Apps]].

## Removing everything

1. **Settings › Maintenance › Remove TaBear from Windows** (on a Mac and on Linux, *Stop being the default browser*), so links go back to another browser.
2. Uninstall: Windows Settings › Apps (`winget uninstall rgdevment.LinkUnbound`), drag `tabear.app` to the Trash (`brew uninstall --cask tabear`), or on Linux `sudo apt remove tabear` or `sudo dnf remove tabear`.
3. Delete the data folder above. On Windows, also `%APPDATA%\LinkUnbound\` if a very old version left it.
4. On a Mac, optionally: `~/Library/Preferences/dev.rgdevment.linkunbound.plist`, and the login item under System Settings › General › Login Items.
5. On Linux, optionally: `~/.config/autostart/dev.rgdevment.linkunbound.desktop`, if you had turned on *Launch at system startup*.

After that, nothing of TaBear is left on your system.

**Settings › Maintenance › Reset the configuration** is the in-between option: it deletes every rule and browser without uninstalling.
