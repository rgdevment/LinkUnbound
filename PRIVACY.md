# Privacy Policy

**Last updated:** December 17, 2026

---

## The Short Version

**Everything stays on your computer.** tabear does not collect, transmit, or share any of your data. There is no cloud, no accounts, no telemetry, no analytics, no tracking. Nothing leaves your machine.

This is a technical fact you can verify yourself: the entire source code is [open and public](https://github.com/rgdevment/LinkUnbound). Read the code, run a network monitor, check for yourself.

---

## Privacy Philosophy

tabear was built with privacy as the foundation, not an afterthought. Every design decision starts from the same principle: **your data stays on your machine.**

- **Local-only by design** — Your data never leaves your computer.
- **No telemetry** — No measurement, no tracking, no analysis of your usage.
- **No analytics** — No Google Analytics, no App Insights, no Sentry, nothing.
- **No accounts** — No sign-up, no login, no user profiles.
- **No cloud sync** — Your configuration is yours alone.
- **No automatic reporting** — Nothing is sent anywhere without your explicit action.
- **Fully auditable** — Every line of code is open source under [GPLv3](LICENSE).

---

## What Data Does tabear Store?

tabear stores only what it needs to function:

### Browser List

| Data               | Purpose                           | Format |
| :----------------- | :-------------------------------- | :----- |
| Browser name       | Display in picker                 | JSON   |
| Executable path    | Launch the selected browser       | JSON   |
| Icon path          | Show browser icon in picker       | JSON   |
| Extra arguments    | Custom launch flags (if any)      | JSON   |
| Custom flag        | Distinguish manually-added browsers | JSON |

### Domain Rules

| Data            | Purpose                                             | Format |
| :-------------- | :-------------------------------------------------- | :----- |
| What it covers  | A site, a host or one exact address (e.g., `github.com`) | JSON |
| Browser ID      | Which browser opens that domain                     | JSON   |
| Originating app | Scope the rule to the app a link came from          | JSON   |
| Private flag    | Whether the rule opens the link in a private window | JSON   |

A rule for one exact address keeps that address whole, query string included, because that is
what it has to match. If a link carries a session or a reset token, choose the site or the host
instead of "this address" when you ask tabear to remember it.

### Originating Application

To offer "always open links from this app here", tabear has to know which
application asked the system to open the link. It is read like this:

| Platform | How the origin is determined                     | Reliability |
| :------- | :----------------------------------------------- | :---------- |
| Windows  | The application in the foreground at that moment | Approximate |
| macOS    | The application in the foreground at that moment | Approximate |

Neither system reports which application opened a link, so the foreground app stands in for it. tabear itself is never taken for the origin. On Windows the application is named by its executable (`slack`); on macOS a rule keeps its bundle identifier (`com.tinyspeck.slackmacgap`), which does not change with the system language, and the picker and Settings show its name. An app-scoped rule is only written when you tick "always open" on a link whose origin is known.

What this means in practice:

- **Only the application's name and identifier are read.** Not its windows, not its title, not
  its contents. The shell counts as an application like any other: a link
  opened from a file on the desktop reports `explorer`, and whether that is
  worth a rule is yours to decide, not ours. The picker names the rule that
  decided every time one does.
- **It is read at the moment a link arrives.** On macOS the resident also notes which
  application was last brought to the front, in memory only, so a link that arrives while
  nothing is in front still has an origin; on Windows it remembers the origin of the last
  link for the same reason. Neither is written anywhere or kept past the session.
- **It reaches the disk in two places.** It is written to `rules.json` when you
  tick "always open" on a link whose origin is known, and the application's name
  is noted in `apps-seen.json`, described below, so Settings can offer it when
  you write a rule for links from an application.

### Applications Seen

To let you pick the application for a "links from an application" rule instead of typing its
name, the resident notes in `apps-seen.json` each application a link came from:

| Data | Purpose |
| :-- | :-- |
| The application's name and identifier, as the picker shows it (`slack`) | List it in the rule form |
| How many links came from it | Show it next to the name |
| The date of the last one | Put the most recent first |
| On Windows, the path of its program | Show its icon, kept with the others in the `apps` folder under `icons` |

No link, address or page is written there: only which application and when. Only the latest 50
applications are kept. The file is not part of the diagnostic report and never leaves your
computer. **Reset configuration** deletes it, and so can you, whenever you like.

### Links From Other Applications

An application can hand tabear a link through its own address,
`linkunbound://open?url=<link>`, even when tabear is not your default
browser. Such a link is treated exactly like one you clicked:

- **Nothing about it is kept** beyond what a click keeps — the address is held
  in memory while it is routed, like any other.
- **Nothing is sent back** to the application that sent it. It cannot learn
  which browser opened the link, whether a rule decided, or what your rules are.
- **Only web links are accepted.** A file, a script or anything else is dropped
  before it is shown or opened.

### No History, an Error Log

tabear keeps no history of the links it handles. An address you open is held in memory while
it is routed and is written to disk only as part of a rule you asked it to remember.

When something goes wrong — the rules file cannot be read, a browser will not start, a rule cannot
be saved — it writes one line to `errors.log` in its data folder: the time in UTC, what failed and
why. Before a line is written, an address with `://` is cut to its scheme, host and port; one
without, such as `mailto:` or `www.`, is dropped whole; your user folder is written as `~`; and
the account name in any other `Users` or `home` path is replaced by `…`. Only the latest 200 lines
are kept.

The log is never sent anywhere. It leaves your computer only if you share it yourself: it is
included, already redacted, at the end of the diagnostic report (Settings → **About** → *Save
report*), and you can read or delete `errors.log` whenever you like.

### Extracted Icons

Browser icons are extracted locally from installed browser executables and stored as image files, and so are the icons of the applications links came from, under `icons/apps`. These are visual assets only.

### Left by 1.x

An upgrade from 1.x can leave `navigate.log` and `startup_crash.log` in the same folder. 2.x
never writes or reads them; delete them whenever you like.

---

## Where Is Everything Stored?

All data is stored locally under your user profile.

**Windows** — `%USERPROFILE%\.tabear\`, a hidden folder only your account can open. The Microsoft Store build and the one from the installer both read it, so switching from one to the other keeps your rules:

| Data     | Location                                    |
| :------- | :------------------------------------------ |
| Browsers | `%USERPROFILE%\.tabear\browsers.json`       |
| Rules    | `%USERPROFILE%\.tabear\rules.json`          |
| Settings | `%USERPROFILE%\.tabear\preferences.json`    |
| Global shortcut held | `%USERPROFILE%\.tabear\shortcut` |
| Error log | `%USERPROFILE%\.tabear\errors.log` (latest 200 lines, redacted) |
| Applications seen | `%USERPROFILE%\.tabear\apps-seen.json` (latest 50, no links) |
| Lock files | `rules.lock`, `browsers.lock`, `preferences.lock`, `.sources.lock`, empty |
| Kept aside | `rules.1x.json`, `browsers.1x.json` (the 1.x files, kept once when upgrading), `preferences.unread.json` (a preferences file that could not be read) |
| Earlier copies | `%USERPROFILE%\.tabear\earlier\` (the rules and settings of the other build, when both had their own) and `.sources.json` (when the data moved in) |
| Icons    | `%USERPROFILE%\.tabear\icons\`              |
| Last update check | `%LOCALAPPDATA%\LinkUnbound\update.json` (and `updating.json` while one installs), one for each build |
| Feed vouched for | `%LOCALAPPDATA%\LinkUnbound\feed.json`: the date of the newest signed feed accepted and the addresses it announced, one for each build |

Earlier versions kept everything in `%LOCALAPPDATA%\LinkUnbound\`, and the Store build in its own copy of that folder under `%LOCALAPPDATA%\Packages\`. The first start of a newer version copies the data to `.tabear` and leaves the old folder as it was, with a `MOVED.txt` and a `lives-in.txt` that say where it went.

**macOS** — `~/Library/Application Support/LinkUnbound/`:

| Data     | Location                                                         |
| :------- | :--------------------------------------------------------------- |
| Browsers | `~/Library/Application Support/LinkUnbound/browsers.json`        |
| Rules    | `~/Library/Application Support/LinkUnbound/rules.json`           |
| Settings | `~/Library/Application Support/LinkUnbound/preferences.json`     |
| Last update check | `~/Library/Application Support/LinkUnbound/update.json` (and `updating.json` while one installs) |
| Feed vouched for | `~/Library/Application Support/LinkUnbound/feed.json`: the date of the newest signed feed accepted and the addresses it announced |
| Global shortcut held | `~/Library/Application Support/LinkUnbound/shortcut` |
| Error log | `~/Library/Application Support/LinkUnbound/errors.log` (latest 200 lines, redacted) |
| Applications seen | `~/Library/Application Support/LinkUnbound/apps-seen.json` (latest 50, no links) |
| Resident's socket | `~/Library/Application Support/LinkUnbound/shell.sock` |
| Lock files | `rules.lock`, `browsers.lock`, `preferences.lock`, empty |
| Kept aside | `rules.1x.json`, `browsers.1x.json` (the 1.x files, kept once when upgrading), `preferences.unread.json` (a preferences file that could not be read) |
| Icons    | `~/Library/Application Support/LinkUnbound/icons/`               |
| Previous default browser | `~/Library/Preferences/dev.rgdevment.linkunbound.plist` |
| Browser folders you let tabear read, and the ones macOS refused | `~/Library/Preferences/dev.rgdevment.linkunbound.plist` |

On macOS, setting tabear as the default browser records which application held that role before (its bundle identifier, nothing else), so that "stop being the default" can hand the links back to it.

From macOS 27 on, the system keeps the folders where Chrome, Brave, Edge and Firefox store their profiles away from other apps. tabear reads the list of profiles there only after you press «Read profiles» on that browser's screen in Settings, and if macOS refuses, it stops trying until you allow it in System Settings › Privacy & Security › Files & Folders and press «Try again». It records only which of those folders you asked it to read and which macOS refused.

`preferences.json` holds your settings — theme, language, shortcut — and two marks that exist only so the app can ask you for a GitHub star once, at a sensible moment rather than on day one: the date you first opened the settings window, and whether you have already answered. They are read on that screen and nowhere else, they never leave your machine, and deleting the file resets them.

These folders are protected by your operating system's user account permissions. Other users on the same computer cannot access them under normal conditions.

---

## What tabear Does NOT Do

- Does not send data to any server.
- Does not use cookies or tracking technologies.
- Does not create user accounts or profiles.
- Does not share data with third parties.
- Does not use advertising or ad networks.
- Does not monitor your browsing activity beyond processing each link.
- Does not phone home — except the update checker described below.

---

## Network Requests

tabear makes **one type of network request**:

### Update Checker

| Detail        | Value                                                                    |
| :------------ | :----------------------------------------------------------------------- |
| **Purpose**   | Check if a newer version of tabear is available                          |
| **File**      | `release-manifest.json` and its signature, `release-manifest.json.minisig2` |
| **Method**    | GET (read-only)                                                          |
| **Data sent** | Standard HTTP headers only: your IP address, as with any request, and `tabear/<version>` as the user agent |
| **Frequency** | At most once every 24 hours; asked for 20 seconds after the resident starts and every six hours after, and whenever the settings window opens |
| **Timeout**   | 5 seconds a request; after 20 seconds only GitHub is still asked         |
| **On failure**| Silent — the app continues working normally                              |

The file is asked for at these addresses, in this order, and the first one
that answers with a feed that verifies ends the check:

1. **Your own source**, if you set one under **Settings › Application ›
   Updates**. Nobody else's server is asked first.
2. `https://www.tabear.app/update/` — the app's own domain, served by
   **Cloudflare**, which redirects to GitHub.
3. `https://rgment.dev/update/tabear/` — the developer's domain, also on
   **Cloudflare**, which redirects to GitHub.
4. `https://raw.githubusercontent.com/rgdevment/LinkUnbound/manifest/` —
   **GitHub**.
5. The addresses a signed feed announced earlier, kept in `feed.json`. There
   are none today; they exist so a future move of the repository or a domain
   can be announced before it happens.

Each host on the way sees your IP address and the version of tabear in the
user agent, and nothing else. Cloudflare sees it for the two domains; GitHub
sees it for the files and for any download. A redirect means a request to
Cloudflare is followed by one to GitHub.

**Everything is signed.** Every file of the feed carries an SLH-DSA signature
(minisign) made with a key that only the release process holds, and checked against a public
key built into your copy; the signature also names the file and the app, so
one file's signature cannot stand in for another. A source whose file does not
verify, or whose signed date is older than the newest one your copy already
accepted, is skipped and the next one is asked, so an old feed cannot be served
back to roll you backwards. If every source fails, the check fails silently, as
before, and what was found earlier is kept.

If the newest feed you accepted is more than 30 days old, a check asks every
source rather than stopping at the first, and keeps the newest it finds:
somebody who took over one address cannot hold your copy on an old release by
repeating it. **Check now** in **About** always asks every source.

**Your own source** is an advanced option: an `https` address (no port, user,
query or fragment) that serves the same signed files, for example a mirror you
run. What it serves is checked exactly like ours, so a wrong address can only
fail. Leave the field empty to use only ours. To stop the check entirely, turn
off **Look for new versions in the background**; the feed is then only read
while the settings window is open, or when you press **Check now**.

The resident that sits in the tray does not make the request itself: every six
hours it starts the settings binary with no window to ask on its behalf, and
that copy exits when it has written down the answer. The background check has a
switch under **Application** in Settings; off, the feed is only read when the
settings window is open.

**Important:**

- This request is **read-only** — it only downloads a small signed JSON response containing the latest version number. No data is ever uploaded.
- **No URLs, no rules, no browser information, no personal data** is ever sent.
- If an update is found, a strip appears atop the picker and a line under **About** in Settings. When you press Update, the installer is downloaded and run. Nothing is downloaded or installed without that press.
- The app works fully offline if the request fails or is blocked.

### Taking an update

Pressing Update reads the signed channel file for the version you were offered
(`latest.json`, or `candidate.json` for a release candidate) along the same
addresses, then downloads the installer from the releases page on GitHub and
runs it. tabear makes those requests itself; nothing is downloaded or installed
without the press. The channel file has to verify against the feed's key and be
the very file the updater then reads. The installer is verified against a signature key built into
the copy you are running before a single byte of it is executed, and the address
it comes from has to be the release of the version you were offered. On a Mac
the installer asked for is the one built for its chip, so the name of that
download says whether the machine is Apple Silicon or Intel — as a download
made by hand from the releases page would.

A copy installed from the Microsoft Store takes its update from the Store
instead. To name the version on its way, it reads the Store's public listing of
tabear at `displaycatalog.mp.microsoft.com`, asked with a fixed market and
language so the request says nothing about you. Only when that listing cannot
be read does it read the feed above. Nothing is installed from either: only the
Store installs it. A copy installed with Homebrew updates
itself the same way as a downloaded one; `brew upgrade` works as well. A copy
installed with winget came from the same releases page and updates itself the
same way too.

---

## Microsoft Store Distribution

tabear is available through the Microsoft Store. The Store version:

- **Follows the same privacy principles** as the standalone version.
- **Asks the Store about updates**, and reads the Store's public listing of tabear to name the version on its way: a release reaches the Store when its certification lets it through, which is not when it reaches everyone else. The feed above only stands in when that listing cannot be read.
- **Uses MSIX packaging** — installs and uninstalls cleanly with standard Windows mechanisms.
- **Microsoft Store policies** apply to distribution, but tabear itself does not share any data with Microsoft beyond what the Store platform requires for installation and updates.

For Microsoft's own privacy practices, refer to [Microsoft's Privacy Statement](https://privacy.microsoft.com/privacystatement).

---

## Data Deletion

### In-App

Settings → **Maintenance** tab provides:

- **Reset configuration** — clears all browsers, rules, icons and the applications seen, then re-scans installed browsers.
- **Unregister** — removes tabear's browser registration from the system: the registry entries on Windows, `linkunbound://` included; on macOS, hands `http`, `https` and the web document types back to the application that held them before (Safari when none is remembered).

### Complete Removal

**Windows:**

1. Uninstall tabear (via Settings → Apps, the standalone uninstaller, or `winget uninstall rgdevment.LinkUnbound`).
2. Delete the data folder, `%USERPROFILE%\.tabear\`, and the one earlier versions used, `%LOCALAPPDATA%\LinkUnbound\` (and the legacy `%APPDATA%\LinkUnbound\` if present from older versions)

**macOS:**

1. Drag `tabear.app` from `/Applications` to the Trash (or `brew uninstall --cask tabear`, or `brew uninstall --cask linkunbound` if installed under the previous name). The `linkunbound://` address goes with the app: macOS reads it from the app itself.
2. Delete the data folder: `~/Library/Application Support/LinkUnbound/`
3. Optional: remove preferences (`~/Library/Preferences/dev.rgdevment.linkunbound.plist`, and `com.rgdevment.linkunbound.plist` left by 1.x), saved app state under `~/Library/Saved Application State/`, and the login item under System Settings → General → Login Items if one was enabled.

After these steps, no tabear data remains on your system.

---

## Diagnostics Export

tabear can put together a diagnostic report for troubleshooting: Settings → **About** → *Show report*, *Copy report* or *Save report*. All three give the same text, written on your machine and **never sent anywhere** — you decide whether to share it and with whom.

It is one plain-text block, always in English, sized to fit in a GitHub issue. *Save report* writes it as `tabear-report-<date>.txt` on your Desktop; where that folder does not exist, it goes to the system's temporary directory. The message on screen names the exact path it landed in.

### What the report contains

| Line | Content |
| :-- | :-- |
| `tabear report, format 1` | Which layout follows, so it can be read the same way later |
| `app` | The version of tabear and where it came from: Microsoft Store, installer, download or Homebrew |
| `system` | Operating system, its release and build, and the processor architecture |
| `runtime` | The versions of Tauri, Slint and the system webview |
| `up`, `last update` | How long tabear has been running and when it last updated, when that was recorded |
| `data` | Whether the data lives in the usual folder; any other folder is written as `<data>` |
| `registration` | Whether tabear is registered and default, the health check, how many associations it holds, whether it starts with the system and whether Edge is installed |
| `browsers` | The names of the browsers it detected or you added |
| `settings` | Theme, language, the global shortcut, how the picker looks, whether a rule announces itself and how updates are handled; a font you chose is written only as `own` |
| `rules` | How many rules you have and up to 50 of them: what each matches, the application it is tied to, the browser it opens in and whether it opens privately |
| `last 24 h`, `last panic` | How many errors, warnings, crashes and runs that ended without closing were logged in the last day, and the last crash |
| `what went wrong` | The errors and warnings of the log, grouped when only their numbers differ, with how many times each happened |
| `last lines` | The latest lines of the log, with repeated ones folded into a count |

### What the report does not contain

- **The addresses you open.** It carries your rules, not your browsing. A rule for one exact
  address or a prefix is written as its scheme, host and port only (`https://mail.google.com/…`);
  a rule for an ending or a piece of an address shows neither.
- **Passwords, tokens or anything from a URL's authority** — the report drops them. The
  rules file itself does not: a rule for one exact address keeps the whole address.
- **Your user name or folders.** Your user folder is written as `~`, your account name as
  `<user>`, and the owner of any other `Users` or `home` path as `…`.
- **Icons, executables or the contents of any browser profile.**

**Worth knowing before you share one:** the rules lines name the sites you
wrote rules for and the applications they answer to — `from ms-teams`, for
example — and the browsers line lists the browsers installed on the machine.
That is the point of the report, because a rule is usually what decided where a
link went, but it is your information: read it before pasting it into
a public issue.

---

## Children's Privacy

tabear does not collect personal information from anyone, including children under 13. The application has no accounts, no registration, and no data transmission.

---

## Open Source Transparency

The best privacy policy is one you can verify. tabear is **100% open source** under the [GNU General Public License v3.0](LICENSE):

- **Full source code:** [github.com/rgdevment/LinkUnbound](https://github.com/rgdevment/LinkUnbound)
- **Audit the code yourself** — every network request, every file write, every registry read.
- **Report concerns** — [open an issue](https://github.com/rgdevment/LinkUnbound/issues) or [email](mailto:rgdevment@tisty.app).

See our [Security Policy](SECURITY.md) for responsible disclosure guidelines.

---

## Changes to This Policy

If this privacy policy changes, the changes will be:

- Committed to the public repository with a clear commit message.
- Reflected in the "Last updated" date above.
- Documented in the release notes.

Since tabear is open source, any change to privacy behavior would also be visible as a code change before it reaches you.

---

## Contact

- **Email:** [rgdevment@tisty.app](mailto:rgdevment@tisty.app)
- **Issues:** [github.com/rgdevment/LinkUnbound/issues](https://github.com/rgdevment/LinkUnbound/issues)
