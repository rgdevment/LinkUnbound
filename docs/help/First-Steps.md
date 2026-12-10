# First steps

tabear only sees a link when the system sends it there, so the one thing to do after installing is make it the **default browser**. Opening tabear by hand, from the Start menu or from Applications, brings up its settings window; the **Defaults** page is where that happens. It shows, type by type, which app opens links and web pages today.

## Make it the default browser

### Windows

Windows doesn't let any application make itself the default: you choose it in Windows' own Settings.

1. In tabear's settings, page **Defaults**, press **Open tabear in Windows Settings**.
2. Windows opens on tabear's page under Settings › Apps › Default apps, not the general list. Press **Set default**.
3. On the same Windows page you can also pick it for `.pdf`, `.svg` and other optional types, if you want those to go through the picker too. In tabear, **Change in Windows** next to each type takes you there.

Back in tabear, the page checks each type and says *tabear receives all your links*, or how many types are missing.

A copy from the Microsoft Store is registered by its package, so it's chosen under Windows **Settings › Apps › Default apps**.

### macOS

1. In tabear's settings, page **Defaults**, press **Use tabear for everything**.
2. macOS asks you to confirm just once: choose **Use "tabear"**.

That's it. Local `.html` and `.xhtml` files also go through tabear; `.svg` only if you choose it for them in Finder.

If the button doesn't work, you can do the same from **System Settings › Desktop & Dock › Default web browser**.

### Linux

1. In tabear's settings, page **Defaults**, press **Set everything now**.
2. tabear takes the role of web browser for your account at once in your default applications (`mimeapps.list`), for `http`, `https`, `.html` and `.xhtml`, with no dialogs, and remembers the browser that had it.
3. Each type can be set or given back on its own with **Set**. If another program changes it later, the page shows who has it.

No password and no permission is involved: it's a setting of your own account. **Stop being the default browser** gives the links back to the browser that had them.

## Your first link

Click a link anywhere: an email, a chat, a document, a terminal. The [[picker|The-Picker]] appears next to the pointer, showing the address, the app the link came from, and your browsers with their profiles.

- Press a browser's or profile's key (`1`–`9`, then letters) or click it to open the link there.
- Hold **Shift** to open it in a private window.
- Press **`Esc`** to put the picker away without opening anything.

When you notice you always answer the same thing for a site or an app, make a [[rule|Rules]]: choose a reach such as *The whole site* or *From Slack* in the picker before pressing the browser. From then on, those links open straight away.

## Where the app lives

tabear runs in the background, in the **system tray** on Windows and Linux and the **menu bar** on a Mac. It doesn't appear in the Dock or the taskbar.

- **Double-click** the icon, or **right-click › Settings**, to open the settings window.
- **Right-click › Exit** stops it. Closing the settings window does *not* stop it: the part that receives links keeps running.
- The global shortcut **`Alt+Shift+L`** (on a Mac, `⌥⇧L`) opens Settings from anywhere. On Linux with Wayland your desktop asks you to confirm it first. You can change it under [[Settings|Settings#application]].

On Windows, a new tray icon starts in the hidden area behind the **`^`** arrow at the right of the taskbar. Drag it onto the bar, or turn it on under Windows Settings › Personalization › Taskbar › Other system tray icons.

On Linux, a click on the icon opens Settings. GNOME shows the icon only with the AppIndicator extension, which Ubuntu brings turned on; without it, open tabear from the app list. See [[Troubleshooting|Troubleshooting#linux]].

With **Application › Launch at system startup** on, it starts with your session and the first link of the day opens instantly.
