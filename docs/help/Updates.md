# Updates

How TaBear updates depends on where you installed it from.

| Installed from | How it updates |
| :-- | :-- |
| **Microsoft Store** | Through the Store, like any other Store app. TaBear reads the release feed only when the Store's catalog can't be read |
| **GitHub installer** (`.exe`) | Itself, with one press |
| **winget** | Itself, with one press, like a downloaded copy. `winget upgrade --all` skips it; `winget upgrade rgdevment.LinkUnbound` works |
| **Homebrew** | Itself, with one press, like a downloaded copy. `brew upgrade` works as well (and migrates the old `linkunbound` cask to `tabear` automatically) |
| **Disk image** (`.dmg`) | Itself, with one press, once it's in Applications |
| **Linux package** (`.deb`, `.rpm`) | Itself, with one press. The system asks for your password to install the new package. Never without asking |

## How it finds out

TaBear reads a small signed file the project publishes with the latest version number. That's **the only network request it makes on its own**:

- **20 seconds** after it starts, then every **six hours**, and whenever you open the settings window. Those checks only reach the network once every 24 hours; in between they reuse the last answer. **Check now** asks right away.
- **Read-only**: it downloads the version number; nothing about you, your links or your rules is sent.
- If there's no connection, it simply tries later. TaBear works fully offline.

To check only when you ask, turn off **Settings › Application › Look for new versions in the background**. Then it only looks while the settings window is open, or when you press **Check now** in **About**.

### Where it reads from

The file is asked for at these addresses, in order, until one answers with a feed that verifies:

1. your own source, if you set one (below);
2. `www.tabear.app/update/`, on Cloudflare, which redirects to GitHub;
3. `rgment.dev/update/tabear/`, also on Cloudflare, which redirects to GitHub;
4. `raw.githubusercontent.com/rgment-dev/LinkUnbound/manifest/`, on GitHub;
5. any address a signed feed announced earlier.

Each of them sees your IP address and the version of TaBear, nothing else. If one is down, the next is asked; if all are, TaBear tries later.

Every file is **signed** (SLH-DSA, with minisign) with the project's key and checked against a key built into your copy, and carries a date that never goes back. A file that doesn't verify, or that is older than the newest one your copy already accepted, is skipped: nobody in between can offer you an old version as if it were new. If the newest feed accepted is more than 30 days old, TaBear asks every address and keeps the newest; **Check now** always does.

### Your own source

**Settings › Application › Own update source** takes an `https` address that serves the same signed files, for example a mirror. It's asked before ours and checked exactly the same way, so a wrong address can only fail. Leave it empty to use only ours.

## Installing an update

When there's a new version:

- a strip appears at the top of the picker: *Version 2.x ready*, with **Update** and **Not now**;
- **Settings › About** says *Version 2.x is available*, with **Update**.

Pressing **Update** downloads the installer, checks it, and runs it. TaBear restarts on its own a moment later. **Nothing is downloaded or installed until you press it**, unless you turned on **Settings › Application › Install them on their own** (Windows and macOS): then the download follows the check, and it installs while the picker is out of sight.

Before running a single byte of the installer, TaBear verifies its **signature** against a key built into the copy you're running, and checks that it comes from the release of the version you were offered. A tampered or misplaced file is refused (*The download address is not where our releases live*).

On a Mac, the installer downloaded is the one for your chip (Apple Silicon or Intel).

On Linux, TaBear downloads the package of the same kind you installed (`.deb` or `.rpm`) for your machine and checks its signature the same way; then the system asks for your password to install it, and TaBear restarts on its own. If you say no, nothing is installed and your copy stays as it was. There is no installing without asking on Linux: TaBear tells you when there's a new version, and the update waits for your press and your password. After updating, TaBear comes back in the new version without signing out; in another graphical session of the same account, at its next sign-in.

## Release candidates

**Settings › About › Get release candidates** offers versions before they become stable. They arrive sooner and are less tested. Turn it off to go back to stable releases whenever you like.

On a Mac with Homebrew, the `tabear-beta` cask follows pre-releases too.

## When an update can't install

| Message | What to do |
| :-- | :-- |
| *Install it from Microsoft Store: this copy cannot do it on its own* | Open the Store › Library › Get updates |
| *Move TaBear to Applications and open it from there; it cannot update from the disk image* | Drag it to Applications first |
| *This copy cannot replace itself* | Download the new version from [Releases](https://github.com/rgment-dev/LinkUnbound/releases/latest) and install it by hand |
| *This copy was not installed from the .deb or .rpm package, so it cannot update itself; download the package from the web* (Linux) | Install the `.deb` or `.rpm` from [Releases](https://github.com/rgment-dev/LinkUnbound/releases/latest) as in [Installation](Installation#linux-beta); from then on it updates itself |
| *That version is no longer offered; 2.x is* | A newer version came out in the meantime; press Update again |
| *The update downloaded but did not install. If your system never asked for your password, download the package from the web and open it with your software installer* (Linux) | Download the `.deb` or `.rpm` from [Releases](https://github.com/rgment-dev/LinkUnbound/releases/latest) and open it with your software installer, or install it from a terminal as in [Installation](Installation#linux-beta) |
| *The update did not go through* | Try again; if it keeps failing, install by hand and [report it](https://github.com/rgment-dev/LinkUnbound/issues/new) |

The Store version arrives when Microsoft's certification lets it through, which may be a few days after the GitHub release.
