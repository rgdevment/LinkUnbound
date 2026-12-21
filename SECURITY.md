# Security policy

TaBear receives the links you open and decides which browser opens each one. A
link can carry a session or a password reset, so that is a sensitive place to
sit.

This document explains how to report a problem, which versions get fixes, what
TaBear protects and what it does not. For what is stored and what reaches the
network, see [PRIVACY.md](PRIVACY.md).

## Reporting a vulnerability

**Do not open a public issue or pull request.** Use either private channel:

1. **A private advisory on GitHub**, the preferred one:
   [open it here](https://github.com/rgdevment/LinkUnbound/security/advisories/new).
   Only you and the maintainer see it.
2. **Email** <rgdevment@tisty.app>, subject `[SECURITY] short description`.

If you are not sure that something is a security problem, report it this way
too.

### What to include

- What an attacker could do, and to whom.
- The steps to reproduce it.
- The version of TaBear, your operating system and its version, and where your
  copy came from.
- A proof of concept or a suggested fix helps, but is not required.

**Reproduce it before you report it.** Run it for real, on a version that gets
fixes or on the current `main`, and say which one. Never invent output, logs,
steps or measurements. If you worked out a part from the code and could not run
it, say which part.

AI tools are welcome, as in [CONTRIBUTING.md](CONTRIBUTING.md): read and check
what a tool wrote before you send it, and answer the questions yourself.

### What to expect

One person maintains TaBear.

- You will hear back within 7 days.
- Serious and critical reports come first, and are worked on as soon as they are
  confirmed. The rest ship in a regular release.
- There is no fixed date for a fix, but you will be told when it is out.
- You will be credited in the release notes unless you prefer otherwise.
- Good-faith security research will never be met with legal threats, and a
  report will never be dismissed for being inconvenient.

Please give a reasonable time to fix the problem before you publish it.

## Supported versions

| Version | Supported |
| :-- | :-- |
| 2.x | Yes |
| 1.x | No |

Fixes, security ones included, land on `main` and ship in the next release; an
earlier release does not receive them. Always use the
[latest version](https://github.com/rgdevment/LinkUnbound/releases/latest).

## What counts as a vulnerability

**In scope:**

- Reading or changing the rules, the browsers or the settings without
  permission.
- Running something, or gaining privileges, through TaBear.
- A link sent to a browser, a profile or a program that neither you nor a rule
  chose.
- Anything other than an `http` or `https` link getting through
  `linkunbound://`.
- A command injected through a browser's arguments or a link.
- A link, or part of one, kept or shown where this document or
  [PRIVACY.md](PRIVACY.md) says it is not, the diagnostic report included.
- An update accepted without a signature that holds.

**Out of scope:**

- Ideas and bugs with no effect on security. Open
  [an issue](https://github.com/rgdevment/LinkUnbound/issues/new/choose) for those.
- A flaw in a dependency that TaBear does not expose. Report it to its project.
- What the section
  [What it deliberately does not protect](#what-it-deliberately-does-not-protect)
  already says.
- The SmartScreen warning on Windows. The installers are signed with the
  project's own certificate, which Windows does not know.

## What the design protects

- **Your data stays on your computer.** No account, no telemetry and no server
  that receives your links, your rules or your browsers. What reaches the
  network is written out in [PRIVACY.md](PRIVACY.md).
- **There is no history of links.** A link is held in memory while it is routed.
  It reaches the disk only inside a rule you asked for, and the log and the
  diagnostic report cut addresses short.
- **It works as your user.** TaBear writes its registration for your account
  alone; on Linux, the package also lists it for every account. On Windows it
  cannot make itself the default browser: you choose it in Windows' own
  settings. On macOS it asks the system, when you press the button. On Linux it
  writes the choice to your own `mimeapps.list`, when you press the button.
- **It reads little of your browsers.** The list of profiles: their names,
  folders, colours and pictures. Never their history, cookies, passwords or
  bookmarks.
- **An update is verified before it is installed.** The feed that announces
  versions carries SLH-DSA signatures (minisign), and the installer or package
  an Ed25519 one. Both are checked against public keys built into your copy. A
  feed older than the newest one already accepted is skipped, and the installer
  has to come from a GitHub release of the very version offered. It is the
  signature that says whose it is. A Microsoft Store copy is updated by the
  Store.
- **The code is public**, under the [GPL-3.0](LICENSE). Continuous integration
  checks the dependencies for known vulnerabilities, and a maintainer reads
  every outside contribution before merging it.

### Links from other applications

TaBear answers to an address of its own, `linkunbound://open?url=<link>`, so an
application can send it a link without TaBear being the default browser. On
Linux, versions up to 2.19.2 do not register it.

Any program on the computer, and any web page that gets the browser to follow
it, can open that address, so it is treated as untrusted input:

- **One shape only.** The host must be `open`, in any case, with exactly one
  `url` and no fragment. Anything else is dropped and no window opens.
- **No hidden characters.** A link with tabs, line breaks, control characters or
  spaces around it is refused, not cleaned up. What is handed on is the link as
  the URL parser reads it, not the text that was sent.
- **Web links only.** The link inside must be `http` or `https`, with a host.
  `file:`, UNC paths, `javascript:`, `data:`, settings pages, other schemes and
  a `linkunbound://` inside another are refused before anything is shown or
  opened.
- **The same guards as a click.** Nothing a browser would read as a command-line
  switch reaches it, and SafeLinks are unwrapped only when Microsoft serves
  them.
- **It decides nothing on its own.** Your rules or the picker decide where it
  opens, as for a click. That cuts both ways: a page you allowed to open these
  links can choose one that a rule of yours sends to another browser, profile or
  private window without asking. The browser asks before the first one, so allow
  it only for sites you trust.

Uninstalling removes the address. On Windows, so does the option in Settings ›
Maintenance that removes TaBear from Windows, except on a Microsoft Store copy,
whose package owns it.

## What it deliberately does not protect

- **Nothing is encrypted on your computer.** Rules, settings and the log are
  plain files, protected by your operating system's permissions.
- **Whoever uses your user account can do what you can.** A program running as
  you can read those files, change your rules and send TaBear a link.
- **A rule for one exact address keeps all of it**, with any token it carries.
  Choose the site or the host instead when a link is private.
- **It does not judge links.** TaBear chooses a browser. It does not check
  whether a page is safe.

## Questions

- **About security:** <rgdevment@tisty.app>.
- **About anything else:**
  [an issue](https://github.com/rgdevment/LinkUnbound/issues/new/choose).
