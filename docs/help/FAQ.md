# FAQ

**What is TaBear, in one sentence?**
A small app that becomes your default browser and then lets you choose, for every link, which real browser and profile opens it, or remembers the choice for you.

**Who is it for?**
Anyone with more than one browser or profile: work and personal, a client's account, a browser for development and another for everything else. If you've ever had a Teams link open in the wrong profile, it's for you.

**Is it free?**
Yes. Free and open source under the GPL-3.0. No premium tier, no subscription, nothing held back, and that includes using it across a whole company. Only redistributing it inside a product of your own needs [separate terms](https://github.com/rgment-dev/LinkUnbound/blob/main/COMMERCIAL.md).

**Does it track my browsing?**
No. Links are routed in memory and never logged. An address reaches the disk only inside a rule you asked to remember for that exact address. See [[Privacy]].

**Does it need internet?**
No. It works fully offline. The only request it makes on its own is checking whether there's a new version, and you can turn that off. See [[Updates]].

**Is it a browser? Will I lose my extensions or bookmarks?**
It's not a browser; it only receives links and passes them on. Your browsers stay exactly as they are.

**Does it slow down opening links?**
No noticeable delay. The part that receives links is small, written in Rust, and already running in the tray. With **Launch at system startup** on, even the first link of the day opens instantly.

**Which browsers does it support?**
Any browser the system knows about: Chrome, Edge, Firefox, Brave, Vivaldi, Opera, Arc, Safari, LibreWolf, Zen and the rest. You can also add any program by hand, with its own arguments. See [[Browsers and profiles|Browsers-and-Profiles]].

**Does it handle profiles?**
Yes. Profiles are detected for Chromium-based browsers and for Firefox and its relatives, with their name and color, on Windows, Mac and Linux. You can show each one on its own or grouped under its browser. Safari and Arc show as a single destination each. See [[Browsers and profiles|Browsers-and-Profiles]].

**Can a rule depend on the app I clicked in?**
Yes: *"everything from Slack in Brave"*. That kind of rule wins over every address rule. See [[Rules]].

**Does it work with Microsoft SafeLinks?**
Yes. It unwraps them before checking rules, so rules see the real destination, and the picker shows it.

**Why do Teams and Outlook still open Edge?**
Usually because of a setting in those apps; sometimes because of a channel to Edge that Windows 11 doesn't let anyone intercept. See [[Troubleshooting|Troubleshooting#teams-or-outlook-open-edge]].

**Can it open local files?**
Web documents, yes, if you choose TaBear for them: `.html`, `.pdf` and others on Windows; `.html` and `.xhtml` on a Mac and on Linux.

**Is there a keyboard shortcut?**
In the picker: `1`–`9` and then letters to choose, the arrows and `Enter` to open the one that is lit, `Tab` to change what is remembered, `Shift` for private, `Ctrl+P` to pin private, `Ctrl+C` to copy, `Esc` to close (`⌘` instead of `Ctrl` on a Mac). Everywhere: `Alt+Shift+L` opens Settings (on Linux with Wayland, your desktop asks you to confirm it first). Settings works with the keyboard alone too: see [[Settings|Settings#using-tabear-with-the-keyboard]] and [[The picker|The-Picker#opening-the-link]].

**Can I sync rules between computers?**
Not built in, on purpose: there's no cloud. The rules are a plain file (`rules.json`); you can copy it to another computer with TaBear closed. On another system, app rules may not match, since apps are named differently on Windows, macOS and Linux.

**Does it work on Linux?**
Yes, as a beta: with GNOME or KDE Plasma, on Wayland or X11, from a `.deb` or `.rpm` package. So far it has only been tested in virtual machines (Ubuntu 24.04 and 26.04, Debian 13 and Fedora with KDE Plasma), so on real hardware something may still surprise you; if it does, [tell us](https://github.com/rgment-dev/LinkUnbound/issues/new?template=bug_report.yml). On Wayland your desktop decides where the picker opens, because Wayland doesn't let apps place their windows. See [[Installation|Installation#linux-beta]].

**Which languages does it speak?**
English and Spanish, chosen automatically from your system or under **Settings › Application**. Want to add yours? See [[How to help|How-to-Help]].

**Where is my data stored?**
`%USERPROFILE%\.tabear\` on Windows, `~/Library/Application Support/LinkUnbound/` on a Mac, `~/.local/share/LinkUnbound/` on Linux. See [[Privacy]].

**Why does the GitHub installer show a warning on Windows?**
It's signed with a self-signed certificate, because trusted ones cost hundreds of dollars a year. Install from the Microsoft Store to avoid it. See [[Installation]].

**How is it different from other browser pickers?**
One app for Windows, macOS *and* Linux, rules by the app a link came from (not only the address), profiles detected on their own, and signed automatic updates, all without writing a config file. The [README](https://github.com/rgment-dev/LinkUnbound#alternatives) lists the alternatives honestly, in case another one suits you better.

**Who makes it?**
One independent developer, [@rgment-dev](https://github.com/rgment-dev), who also makes [Tisty](https://www.tisty.app/) and [CoPanda](https://www.copanda.app/). No company, no investors.

**How can I support it?**
Star the repository, tell someone about it, or [sponsor it](https://github.com/sponsors/rgment-dev) / [buy a coffee](https://buymeacoffee.com/rgdevment). See [[How to help|How-to-Help]].
