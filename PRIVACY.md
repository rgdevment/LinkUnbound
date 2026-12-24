# Privacy policy

**Last updated:** December 24, 2026

## The short version

Your links, your rules and your browsers stay on your computer. There is no
account and there are no ads. Today TaBear sends no usage statistics and no crash
reports of its own, and if that ever changes it will ask you first.

On its own, it checks whether a newer version exists. That request says only
which version you run, and whoever answers it sees your IP address, as with any
website. You can turn it off.

What TaBear does today is not something you have to take on trust — it is a
property of the code, which is [public and auditable](https://github.com/rgment-dev/LinkUnbound).
Run a network monitor against it if you like.

## What is stored, and how

Everything sits in your user profile, in one folder:

| System | Folder |
| :-- | :-- |
| Windows, installer and Microsoft Store alike | `%USERPROFILE%\.tabear\` |
| macOS | `~/Library/Application Support/LinkUnbound/` |
| Linux | `$XDG_DATA_HOME/LinkUnbound/`, or `~/.local/share/LinkUnbound/` |

**Nothing is encrypted.** Your operating system's permissions keep other
accounts out of that folder.

| File | What it holds |
| :-- | :-- |
| `rules.json` | Your rules: what each one matches, its browser and profile, the application it is tied to and whether it opens in private |
| `browsers.json` | Your browsers: name, path, icon, arguments, order and keys, and the name, folder and colour of each profile. On Windows, also the applications you chose for each kind of file. A browser that is no longer found stays here, and is offered nowhere, until you look for browsers again or reset the configuration |
| `preferences.json` | Your settings, and what TaBear already showed or asked you, so it does not repeat it |
| `apps-seen.json` | The applications links came from (below) |
| `picked` | When you last opened a link. Never which one |
| `tabear.log`, `tabear.log.1` | The log (below) |
| `runs.json` | The version you run, when it last started, whether it closed well and when it last updated |
| `icons/` | The icons of your browsers and applications |
| `shortcut` and other files that start with it | The global shortcut and how it stands |
| `update.json`, `updating.json`, `feed.json` | The last version check, an update under way and the newest feed accepted. On Windows they stay in `%LOCALAPPDATA%\LinkUnbound\` |
| `rules.1x.json`, `browsers.1x.json`, `preferences.unread.json` | Copies set aside when upgrading from 1.x, or when the settings could not be read |
| `safe-graphics` | On Linux, the version in which the settings window failed to draw |
| `*.lock`, `shell.sock`, `prefs.sock` | Empty lock files, and the channels TaBear's own processes speak through: `shell.sock` on macOS and Linux, and `prefs.sock` on macOS, for the settings window |

Outside that folder:

- **The settings window's own storage**, kept by the system's web view: its
  cache and the last theme, contrast and text size. It is in
  `%LOCALAPPDATA%\dev.rgdevment.linkunbound\` on Windows,
  `~/.local/share/dev.rgdevment.linkunbound/` on Linux and WebKit's folders in
  `~/Library/` on macOS.
- **The registration as a browser and the start with the system.** On Windows,
  in the registry under your user. On macOS, with the system. On Linux, in
  `~/.config/mimeapps.list` and `~/.config/autostart/`. Starting with the system
  is on from the first run on Windows, and off until you turn it on elsewhere.
- **On macOS**, `~/Library/Preferences/dev.rgdevment.linkunbound.plist` keeps
  which applications opened links and web pages before TaBear, to hand them
  back, and which browser folders you let it read.
- **On Windows, what earlier versions left.** They kept everything in
  `%LOCALAPPDATA%\LinkUnbound\`, and the Store copy in its own package folder. A
  newer version copies it to `.tabear` and leaves the old folder as it was, with
  a note saying where it went. If both copies had rules, the other ones are kept
  in `.tabear\earlier\`.

### Your rules

A rule for one exact address keeps that address whole, query included, because
that is what it has to match. One for what an address starts with keeps its host
and path. If a link carries a session or a reset token, choose the site or the
host instead.

### The application a link came from

To offer a rule for the links of one application, TaBear has to know which one
opened the link:

| System | How it is known |
| :-- | :-- |
| Windows, macOS | The application in front at that moment, since the system does not say which one opened the link |
| Linux | The program that called TaBear. When that is not clear, it stays blank |

It reads the application's name and identifier and, on Windows, the path of its
program. Never its windows' titles or contents. The last one is held in memory
for a link that arrives with nothing in front.

`apps-seen.json` notes each application that a link came from: its name and
identifier, how many links came from it, the date of the last one and, on
Windows, the path of its program. It holds no link and no address, and only the
latest 50 applications. It lets you pick one from a list when you write a rule.
**Reset the configuration** deletes it.

### Your browsers' profiles

TaBear reads the list of profiles that each browser keeps: their names, folders,
colours and pictures. It does not read history, cookies, passwords or bookmarks.

From macOS 27 on, the system keeps the folders of Chrome, Brave, Edge and
Firefox away from other applications. There, TaBear reads them only after you
press **Read profiles** on that browser's screen.

### No history, and a log

TaBear keeps no history of the links it handles. A link is held in memory while
it is routed, and reaches the disk only inside a rule you asked for.

`tabear.log` notes when TaBear started, updated or closed without saying so, and
what failed. Before a line is written, an address is cut to its scheme, host and
port, or dropped when it has no `://`; your user folder is written as `~`; and
other account names in a path are replaced by `…`. At about 1 MiB it becomes
`tabear.log.1`, which replaces the one before, and a new one starts. It never
leaves your computer unless you share it.

### Links from other applications

An application can hand TaBear a link through `linkunbound://open?url=<link>`,
even when TaBear is not your default browser. It is treated like a link you
clicked: nothing more is kept, and only `http` and `https` links are accepted.
The application gets nothing back: not which browser opened it, whether a rule
decided or what your rules are. On Linux, versions up to 2.19.2 do not register
that address.

## What TaBear does not do

- Does not send your links, your rules, your browsers or your settings anywhere.
- Does not create accounts or profiles.
- Does not use cookies, analytics, advertising, or tracking of any kind.
- Does not share your data with third parties on its own.
- Does not upload crash reports.
- Does not make background network calls beyond those named here.

## The request TaBear makes on its own

This is the version check. A copy from the Microsoft Store does not make it on
its own; see the next section.

| | |
| :--- | :--- |
| **Why** | To tell you a newer TaBear exists |
| **What it asks for** | `release-manifest.json` and its signature, `release-manifest.json.minisig2`, from the first of these that answers with a file it can believe, in this order: your own source, if you set one; `https://www.tabear.app/update/`; `https://rgment.dev/update/tabear/`; `https://raw.githubusercontent.com/rgment-dev/LinkUnbound/manifest/`; and the addresses a signed file announced |
| **Who sees it** | The two domains are served through Cloudflare and redirect to GitHub, so both see it. The third address is GitHub's. Your own source is whoever runs it. Whoever maintains TaBear sees how many version checks arrive, by version and country |
| **What it sends** | A GET with your IP address, as any request has, and `tabear/<version>`. When a file does not verify, it is asked for once more with the time added, so no cache answers. Nothing is uploaded |
| **How often** | 20 seconds after TaBear starts and every six hours, and when Settings opens, but not again within 24 hours of a check that was answered. **Check now** asks at once, and asks every address |
| **Timeout** | 5 seconds for each request. After 20 seconds, only GitHub is still asked |
| **If it fails** | Nothing is said, and it tries again at the next turn |
| **How to turn it off** | **Look for new versions in the background**, in Settings › Application. After that it asks only when Settings opens or you press **Check now** |

**Everything is signed.** Each file of the feed carries an SLH-DSA signature
(minisign), checked against public keys built into your copy. It names the file
and the application, so one cannot stand in for another. A source whose file
does not verify, or is older than the newest one already accepted, is skipped.
When the newest feed accepted is more than 30 days old, every address is asked,
so whoever took over one of them cannot hold you on an old version.

**Your own source** is an `https` address that serves the same signed files. It
is asked first and held to the same checks, so a wrong address can only fail.

## If TaBear came from the Microsoft Store

That copy makes no check in the background. While Settings is open, at most
every half hour or when you press **Check now**, it asks the Store, through
Windows, whether there is an update. It also reads TaBear's page in the Store's
public catalog, at `displaycatalog.mp.microsoft.com`, to name the version. That
request carries your IP address and `tabear/<version>`, with a fixed market and
language. Only if the catalog cannot be read does it read the feed above.

The Store downloads and installs the update.

The Store gives the developer figures added up over many computers, such as
downloads, crashes and versions. They come from Microsoft, not from TaBear.

What Microsoft does with what the Store sees is in [its privacy
statement](https://privacy.microsoft.com/privacystatement).

## The requests only you can start

**Update** reads the signed channel file for the version you were offered,
`latest.json` or `candidate.json`, from the same addresses. Then it downloads
the installer or package from a GitHub release of that very version, and checks
its signature, which says whose it is, before installing it. GitHub sees your IP
address, the name of the file, which tells your system and processor, and the
updater's own name, `tauri-plugin-updater`. On Linux, the system asks for your
password and your package manager installs it.

**If you turned on Install updates on their own** (off until you do, on Windows
and macOS, and not on a Store copy), that same download follows a check by
itself, and installs while the picker is out of sight.

Copies from winget, Homebrew, the `.deb` and the `.rpm` update the same way. The
Windows installer downloads WebView2 from Microsoft if your system lacks it.

Links in TaBear's own windows, such as the repository or the changelog, open in
your browser when you press them. TaBear does not request them.

## A report for a bug

Settings › Maintenance can show, copy or save a report. It is plain text, in English,
made on your computer and **never sent anywhere**. Saved, it is
`tabear-report-<date>.txt` on your Desktop, or in the temporary folder if there
is none.

It holds:

- The version of TaBear, where it came from, how long it has been running and
  when it last updated.
- Your system, its version and processor, and the versions of the parts TaBear
  is built on.
- How TaBear is registered, and whether its data is in the usual folder.
- The names of your browsers and your settings.
- How many rules you have and up to 50 of them: what each one matches, its
  application, its browser and whether it opens in private.
- The errors of the log, grouped, and its latest lines.

It leaves out:

- The addresses you open. A rule for an exact address or for what one starts
  with shows only its scheme, host and port, and one for an ending or a piece
  shows neither.
- Your user name and folders, written as `<user>` and `~`.
- The applications seen, the icons and anything inside a browser's profile.

**Read it before you share it.** The rules name the sites and applications you
wrote them for, and the report names the browsers you have.

## Deleting your data

**Reset the configuration**, in Settings › Maintenance, deletes your rules, your
browsers, the applications seen, the icons and the copies set aside from earlier
versions. It keeps your settings and the log.

**Uninstalling leaves your data in place**, unless you ask for more on Windows.
There, it always clears the settings window's storage, the last version check
and, when no Microsoft Store copy is installed, the icons. Tick **Delete the
application data** to delete the rest. To remove it all:

1. In Settings › Maintenance, remove TaBear from Windows, or stop being the
   default browser on macOS and Linux, so your links go back to another browser.
2. Uninstall TaBear. On Windows, tick **Delete the application data**. A Microsoft
   Store copy shares the folder, so while one is installed the data stays.
3. Delete these folders, where they still exist:

| System | What to delete |
| :-- | :-- |
| Windows | `%USERPROFILE%\.tabear\`, `%LOCALAPPDATA%\LinkUnbound\`, `%LOCALAPPDATA%\dev.rgdevment.linkunbound\` and, from very old versions, `%APPDATA%\LinkUnbound\` |
| macOS | `~/Library/Application Support/LinkUnbound/`, `~/Library/Preferences/dev.rgdevment.linkunbound.plist`, `~/Library/Preferences/com.rgdevment.linkunbound.plist`, `~/Library/Saved Application State/dev.rgdevment.linkunbound.savedState`, and the folders named `dev.rgdevment.linkunbound` in `~/Library/WebKit/` and `~/Library/Caches/` |
| Linux | `~/.local/share/LinkUnbound/`, `~/.local/share/dev.rgdevment.linkunbound/` and `~/.config/autostart/dev.rgdevment.linkunbound.desktop` |

On a Mac, also take TaBear out of System Settings › General › Login Items if it
is still there.

Reports you saved stay where you saved them.

## Children's privacy

TaBear collects no personal information from anyone, of any age. There are no
accounts and no registration.

## Changes to this policy

Any change is committed to the public repository with a clear message, updates
the date above, and appears in the release notes. Because the project is open
source, a change in privacy behaviour would be visible as a code change before
it ever reached you.

## Contact

Write to <rgdevment@tisty.app>. For a security problem, follow
[SECURITY.md](SECURITY.md).
