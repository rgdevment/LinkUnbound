# FAQ

**What is tabear, in one sentence?**
A small app that becomes your default browser and then lets you choose, for every link, which real browser and profile opens it, or remembers the choice for you.

**Who is it for?**
Anyone with more than one browser or profile: work and personal, a client's account, a browser for development and another for everything else. If you've ever had a Teams link open in the wrong profile, it's for you.

**Is it free?**
Yes. Free and open source under the GPL-3.0. No premium tier, no subscription, nothing held back, and that includes using it across a whole company. Only redistributing it inside a product of your own needs [separate terms](https://github.com/rgdevment/LinkUnbound/blob/main/COMMERCIAL.md).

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
Yes, Chromium-based browsers' profiles are detected and listed on their own. Firefox profiles can be added by hand.

**Can a rule depend on the app I clicked in?**
Yes: *"everything from Slack in Brave"*. That kind of rule wins over every address rule. See [[Rules]].

**Does it work with Microsoft SafeLinks?**
Yes. It unwraps them before checking rules, so rules see the real destination, and the picker shows it.

**Why do Teams and Outlook still open Edge?**
Usually because of a setting in those apps; sometimes because of a channel to Edge that Windows 11 doesn't let anyone intercept. See [[Troubleshooting|Troubleshooting#teams-or-outlook-open-edge]].

**Can it open local files?**
Web documents, yes, if you choose tabear for them: `.html`, `.pdf` and others on Windows; `.html` and `.xhtml` on a Mac.

**Is there a keyboard shortcut?**
In the picker: `1`–`9` to choose, `Shift` for private, `Ctrl+P` to pin private, arrows or `Tab` for the reach, `Ctrl+C` to copy, `Esc` to close (`⌘` instead of `Ctrl` on a Mac). Everywhere: `Alt+Shift+L` opens Settings. See [[The picker|The-Picker]].

**Can I sync rules between computers?**
Not built in, on purpose: there's no cloud. The rules are a plain file (`rules.json`); you can copy it to another computer with tabear closed. On another system, app rules may not match, since apps are named differently on Windows and macOS.

**Does it work on Linux?**
No, only Windows 10/11 and macOS 13 or newer. For Linux, [Junction](https://github.com/sonnyp/Junction) does something similar.

**Which languages does it speak?**
English and Spanish, chosen automatically from your system or under **Settings › Application**. Want to add yours? See [[How to help|How-to-Help]].

**Where is my data stored?**
`%LOCALAPPDATA%\LinkUnbound\` on Windows, `~/Library/Application Support/LinkUnbound/` on a Mac. See [[Privacy]].

**Why does the GitHub installer show a warning on Windows?**
It's signed with a self-signed certificate, because trusted ones cost hundreds of dollars a year. Install from the Microsoft Store to avoid it. See [[Installation]].

**How is it different from other browser pickers?**
One app for Windows *and* macOS, rules by the app a link came from (not only the address), profiles detected on their own, and signed automatic updates, all without writing a config file. The [README](https://github.com/rgdevment/LinkUnbound#alternatives) lists the alternatives honestly, in case another one suits you better.

**Who makes it?**
One independent developer, [@rgdevment](https://github.com/rgdevment), who also makes [Tisty](https://www.tisty.app/) and [CoPanda](https://www.copanda.app/). No company, no investors.

**How can I support it?**
Star the repository, tell someone about it, or [sponsor it](https://github.com/sponsors/rgdevment) / [buy a coffee](https://buymeacoffee.com/rgdevment). See [[How to help|How-to-Help]].
