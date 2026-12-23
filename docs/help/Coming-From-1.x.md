# Coming from 1.x

TaBear 2.0 is a rewrite of LinkUnbound 1.x: a new picker, a new settings window, rules by app, and its own format for rules and preferences. It doesn't promise to carry over everything from LinkUnbound 1.x. It starts from what it can read and keeps the rest out of the way, so you can always go back.

## Windows

**Remove 1.x first.** If both are installed, they fight over the same registration. The 2.0 installer offers to remove a standalone 1.x when it finds one. A 1.x installed from the Microsoft Store has to be uninstalled by hand (Settings › Apps).

**What's carried over.** From a standalone 1.x install, TaBear copies your rules and browsers from `%LOCALAPPDATA%\LinkUnbound\` to `%USERPROFILE%\.tabear\`, and leaves the old folder as it was. Before writing its own format, it keeps a copy of the originals as `rules.1x.json` and `browsers.1x.json`.

A Store copy of 1.x kept its files inside its package, and those aren't read: you'll start with no rules.

**Going back to 1.x.** Uninstall 2.0 without deleting its data and install 1.x again: it reads `%LOCALAPPDATA%\LinkUnbound\`. If an earlier 2.x left `rules.1x.json` and `browsers.1x.json` in that folder, copy them over `rules.json` and `browsers.json` first.

## macOS

2.0 has a new bundle identifier (`dev.rgdevment.linkunbound`; 1.x was `com.rgdevment.linkunbound`), so macOS sees them as **two different applications**. Nothing from 1.x is read.

1. Quit 1.x and remove it. If 2.0 notices that 1.x is still installed, **Settings › Defaults** offers **Remove the older version**, which moves it to the Trash.
2. Open 2.0's settings and set TaBear as the default browser again (**Defaults › Use TaBear for everything**).
3. If an old entry is left in System Settings › General › Login Items, remove it.

If you installed the previous cask with Homebrew (`linkunbound`), Homebrew migrates it to `tabear` automatically.

## Leftovers you can delete

- `navigate.log` and `startup_crash.log` in the data folder: 1.x wrote them, 2.x never reads them.
- `%APPDATA%\LinkUnbound\` on Windows, from very old versions.
- On a Mac, `~/Library/Preferences/com.rgdevment.linkunbound.plist`.

## The 1.x line

1.x ended at 1.4.x and no longer receives fixes, security ones included. Everything lands on 2.x.
