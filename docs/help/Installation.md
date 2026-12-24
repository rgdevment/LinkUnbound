# Installation

## Requirements

- **Windows 10 or 11**, **macOS 13 (Ventura)** or newer, or **Linux** with GNOME or KDE Plasma (see [Linux](#linux-beta)).
- At least two browsers installed. With only one there is nothing to choose.

## Windows

### Microsoft Store (recommended)

[Get TaBear from the Microsoft Store](https://apps.microsoft.com/detail/9N9F7C8Q43KC). One click, no security warnings, and the Store keeps it up to date.

### winget

```powershell
winget install tabear
```

The Windows Package Manager takes the same installer from GitHub Releases, checks it against the hash in its catalogue, and installs it for your user. From then on TaBear keeps itself up to date, so `winget upgrade --all` leaves it alone; `winget upgrade rgdevment.LinkUnbound` still works when you name it.

### Standalone installer

Download the `.exe` from [GitHub Releases](https://github.com/rgment-dev/LinkUnbound/releases/latest) and run it. The installer:

1. registers TaBear as a browser Windows can offer,
2. starts it, so it is already in the tray,
3. offers to remove LinkUnbound 1.x if it finds it (see [[Coming from 1.x|Coming-From-1.x]]).

**Security warnings.** TaBear is an independent project, and the installer is signed with a self-signed certificate. Because of that:

- Chrome or Edge may hold the download: choose **Keep** or **Keep anyway**.
- SmartScreen may say *Windows protected your PC*: choose **More info › Run anyway**. It only happens once.

A trusted code-signing certificate costs between 200 and 800 dollars a year. The code is fully open, so you can read every line instead. If you'd rather not see any warning, use the Microsoft Store.

## macOS

### Homebrew (recommended)

```bash
brew tap rgment-dev/tap
brew trust rgment-dev/tap
brew install --cask rgment-dev/tap/tabear
```

The app is signed and notarized by Apple. Homebrew picks the right build for your chip on its own. If you previously installed the `linkunbound` cask, Homebrew migrates it to `tabear` automatically.

If you added the tap when it was called `rgdevment/tap`, the next `brew update` renames it to `rgment-dev/tap` and stops trusting it. Run `brew trust rgment-dev/tap` once so Homebrew goes on updating TaBear. The updates from the app itself do not depend on this.

To try pre-releases instead:

```bash
brew install --cask rgment-dev/tap/tabear-beta
```

### Disk image

Download the `.dmg` from [GitHub Releases](https://github.com/rgment-dev/LinkUnbound/releases/latest). There are two:

| File | For |
| :-- | :-- |
| `…aarch64.dmg` | Apple Silicon (M1, M2, M3, M4…) |
| `…x86_64.dmg` | Intel Macs |

Apple menu › **About This Mac** says which chip yours has.

Open the image and **drag TaBear to Applications**. Then open it from Applications, not from the disk image: a copy running from the image can't be set as the default browser, because the path it would register disappears once the image is ejected. Settings warns you if you try.

## Linux (beta)

### `.deb` or `.rpm` package

Download the package for your system and your machine from [GitHub Releases](https://github.com/rgment-dev/LinkUnbound/releases/latest):

| File | For |
| :-- | :-- |
| `…-linux-x86_64.deb` | Ubuntu and Debian on Intel or AMD |
| `…-linux-aarch64.deb` | Ubuntu and Debian on ARM |
| `…-linux-x86_64.rpm` | Fedora on Intel or AMD |
| `…-linux-aarch64.rpm` | Fedora on ARM |

`uname -m` in a terminal says which one yours is. Then install it from the folder you downloaded it to:

```bash
# Ubuntu, Debian
sudo apt install ./tabear-*-linux-x86_64.deb
# Fedora
sudo dnf install ./tabear-*-linux-x86_64.rpm
```

The package manager pulls in what TaBear needs, and TaBear shows up in your app list. From then on it updates itself (see [[Updates]]). There is no apt or dnf repository, Flatpak or Snap.

### What your desktop needs

- **GNOME or KDE Plasma**, on **Wayland or X11**.
- **WebKitGTK 4.1, version 2.44 or newer**, which draws the settings window: Ubuntu 24.04 or newer, Debian 13 and Fedora have it.
- **The global shortcut** goes through your desktop's GlobalShortcuts portal on Wayland: GNOME 48 or newer, and Plasma 6. GNOME 46 (Ubuntu 24.04) doesn't have it, so there you create the shortcut yourself (see [[Troubleshooting|Troubleshooting#linux]]). On X11 it works without asking.
- **The tray icon** is a StatusNotifierItem. Plasma shows it; GNOME needs the AppIndicator extension, which Ubuntu brings turned on. Without it TaBear still works, and you open it from the app list.
- **NVIDIA's driver:** if the settings window comes up black, start TaBear with `LINKUNBOUND_SAFE_GRAPHICS=1` (see [[Troubleshooting|Troubleshooting#linux]]).

Linux support is new and has only been tested in virtual machines: Ubuntu 24.04 and 26.04, Debian 13 and Fedora with KDE Plasma, on GNOME and KDE with Wayland and X11. Real hardware and other desktops may still hold surprises, so tell us how it goes: [report a bug](https://github.com/rgment-dev/LinkUnbound/issues/new?template=bug_report.yml) or [ask a question](https://github.com/rgment-dev/LinkUnbound/issues/new?template=question.yml).

## After installing

Go to [[First steps|First-Steps]]: TaBear does nothing until it's the default browser.

## Uninstalling

**Windows:** Settings › Apps › TaBear › Uninstall (or the standalone uninstaller, or `winget uninstall rgdevment.LinkUnbound`). Your rules and browsers are kept unless you tick **Delete the application data** in the uninstaller.

**Linux:** `sudo apt remove tabear` or `sudo dnf remove tabear`. Your rules and browsers are kept unless you delete `~/.local/share/LinkUnbound/` too.

**macOS:** drag `tabear.app` to the Trash, or `brew uninstall --cask tabear` (Homebrew migrates the old `linkunbound` cask automatically). To leave nothing behind, also delete `~/Library/Application Support/LinkUnbound/`.

Before uninstalling, it's worth using **Settings › Maintenance › Remove TaBear from Windows** (or *Stop being the default browser* on a Mac and on Linux), so the links go back to another browser cleanly. More in [[Privacy|Privacy#removing-everything]].
