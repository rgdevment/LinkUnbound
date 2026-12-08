# Rules

A rule tells tabear *"links like this one always open there"*, so it stops asking. You make them from the [[picker|The-Picker]] while you work, or from **Settings › Rules** before you need them.

![The Rules page: Teams, Slack and some sites go to Vivaldi's work profile, others to Chrome or Firefox](https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/store/screenshots/en/03-rules.png)

## The four reaches

| Reach | Written as | Matches |
| :-- | :-- | :-- |
| **This URL** | `https://docs.google.com/document/d/abc` | That exact address |
| **Subdomain** (host) | `docs.google.com` | Every link on that host, and nothing else |
| **Site** | `google.com` | The site and every subdomain: `mail.google.com`, `drive.google.com`… |
| **From** (an app) | `Slack` | Every link that app sends, whatever the address |

Each rule names a **browser** (and profile) and can ask for a **private window**, if that browser has one.

## Which rule wins

When several rules match one link:

1. **A rule tied to an app wins over every address rule.** Naming the origin is a deliberate choice: *"everything from Teams goes to Edge"* should not be overruled by a general rule for `github.com`.
2. Among the rest, **the most precise wins**: an exact URL before a subdomain, and a subdomain before the whole site.
3. Between two rules of the same kind, the one **higher in the list** answers.

### Example

| Rule | Opens in |
| :-- | :-- |
| Site `google.com` | Firefox |
| Subdomain `docs.google.com` | Chrome · Work |
| From `Slack` | Brave |

- `https://mail.google.com/…` from your email → **Firefox** (only the site rule matches).
- `https://docs.google.com/…` from your email → **Chrome · Work** (the subdomain is more precise than the site).
- `https://docs.google.com/…` clicked in Slack → **Brave** (the app rule beats every address rule).

## When a rule decides

The link opens straight away, and a small notice appears in a corner of the screen: *Opened in Firefox · A rule decided for google.com*, with an **Undo** button for six seconds. The notice never takes the keyboard, so you can keep typing.

**Undo** deletes the rule that just decided. That link is already open, but from the next one on, the links it covered ask you again. It's the quick way out of a rule you made by mistake.

If you'd rather not see the notice, turn off **Settings › Application › Warn when a rule opens without asking**.

If the rule's browser is gone or won't start, the notice says *The rule could not open …* and offers *Pick a browser this time*.

## Managing rules in Settings

**Settings › Rules** lists every rule, with how many there are.

- **Change the browser** of a rule from its menu, without touching its reach.
- **Delete** a rule with its button. The links it covered will ask you again.
- **Add a rule** opens a small form:
  - **When**: *This exact URL*, *This domain*, *The whole site* or *Links from an application*.
  - The value: an address, a domain, a site, or the app's name as the picker shows it (*Slack*, from «From Slack»).
  - **Open in**: the browser and profile.
  - **In a private window**, if you want it.

The form checks what you type and tells you what's wrong in plain words:

| Message | Meaning |
| :-- | :-- |
| *That is not a full address; start with https://* | *This exact URL* needs the whole address |
| *That is not a domain; try something like docs.google.com* | What you typed can't be a host |
| *A lone name is not a site* | `intranet` isn't a site; choose *Subdomain*, or type a full domain |
| *Many sites share that ending; name one of them, like bbc.co.uk* | A site rule for `co.uk` or `github.io` would cover thousands of unrelated sites, so it's refused |
| *That browser has no private window* | Untick *In a private window*, or pick another browser |
| *There is a rule for that already* | Change the existing one in the list instead |

## Good to know

- Saving a rule for something that already has one **replaces** it; it never leaves two rules fighting.
- An app rule is only offered when the app is known. A link opened from a file on the desktop reports the system shell (`explorer` on Windows); whether that's worth a rule is up to you.
- On a Mac, an app rule is stored by the app's bundle identifier (`com.tinyspeck.slackmacgap`), so it keeps working if you change the system language.
- Rules live in `rules.json`, in your data folder. See [[Privacy]].
- **Settings › Maintenance › Reset the configuration** deletes every rule at once.
