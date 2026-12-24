# Contributing to TaBear

Thank you for considering a contribution to **TaBear**. Whether it is your first
one or your hundredth, you are welcome here, in English or in Spanish.

## Before you open a pull request

1. **Start from an issue.** Open one, or pick one that is already open.
2. **Branch** from the latest `main`, named `kind/what`.
3. **Make the change**, and nothing beside it, with a test where it can have one.
4. **Run what CI runs**, as [Build and check](#build-and-check) lists it.
5. **Open the pull request**, fill in the template and write `Refs #123` in the
   description.
6. **Sign the [CLA](#license-and-cla)** the first time, with the comment the bot
   asks for.

### Issue first

Every pull request starts from an open issue, translations and documentation
included, and a check looks for the link. For anything large, wait for a
maintainer's answer before you write code, so nobody builds what would not be
merged. Only the maintainer's own pull requests and the ones a bot opens are
exempt.

Link it by writing `Refs #123` in the description. The check does not read links
made from the sidebar. Do not write `Closes` or `Fixes` before the number: the
issue stays open until the release that ships the change.

### Using AI

AI tools are welcome. The person who opens the pull request answers for it.

- Understand every line you send, and be able to explain it in your own words.
- Run it for real. Never invent output, logs, steps or measurements.
- Read and edit what a tool wrote before you post it, in an issue as much as in a
  pull request, and answer the review yourself.
- No agent opens issues, pull requests or comments that a person did not read
  first.
- You do not need to say which tool you used. Leave its name out of the branch,
  the commits and the pull request, and drop any trailer it adds.
- Coding agents follow [AGENTS.md](AGENTS.md). Only the maintainer edits that
  file: propose a change to it in an issue.

A pull request that skips this may be closed without a review.

## Build and check

You need:

- [Rust](https://rustup.rs) from the stable channel; `rust-toolchain.toml` brings
  `rustfmt` and `clippy` with it.
- [Node.js](https://nodejs.org) 26, the version CI runs. The oldest the window's
  tools accept are 22.22.2 and 24.15.
- [pnpm](https://pnpm.io/installation) 12, for the packages of the window and the prose.
- Bash for the scripts and the hooks: Git Bash on Windows.
- **[cargo-nextest](https://nexte.st/)**, for the tests:
  `cargo install cargo-nextest --locked`.
- **Windows 10/11:** Visual Studio 2022 with Desktop development with C++, and the
  WebView2 runtime, which ships with Windows 11.
- **macOS 13 (Ventura) or newer:** Xcode 15 or newer.
- **Linux:** a C compiler and the libraries the window and the picker link. On
  Ubuntu 24.04:

  ```sh
  sudo apt-get install build-essential libgtk-3-dev libfontconfig1-dev libfreetype6-dev \
    libxkbcommon-dev libwayland-dev libxcb1-dev libwebkit2gtk-4.1-dev libsoup-3.0-dev \
    libjavascriptcoregtk-4.1-dev
  ```

Fork the repository, clone your fork, and branch from this repository's `main`:

```sh
git remote add upstream https://github.com/rgment-dev/LinkUnbound.git
git fetch upstream && git switch --no-track -c feat/my-improvement upstream/main
pnpm install && pnpm --dir app install    # the first one also turns the hooks on
```

### Run it

The settings window carries the resident inside, so build the resident first:
without it, nothing that compiles the whole workspace gets past the first step.

```sh
bash scripts/sidecar.sh
cd app && pnpm run tauri dev      # the settings window, with hot reload
```

`cargo run -p linkunbound-shell -- https://example.org` opens the picker for a
link, and `cargo run -p linkunbound-shell --example preview` opens it with sample
rows and no resident; its flags are listed at the top of
`crates/linkunbound-shell/examples/preview.rs`.

For a release build, run `bash scripts/sidecar.sh release` and then
`pnpm run tauri build` from `app/`, never `cargo build` alone: that one does not
rebuild the front end, and the window opens empty.

### Run what CI runs

```sh
pnpm run lint:md
bash scripts/rules.sh
bash scripts/commits.sh upstream/main..HEAD
bash scripts/sidecar.sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
pnpm --dir app run lint && pnpm --dir app run build && pnpm --dir app test
```

`cargo nextest` gives each test its own process; under a plain `cargo test`, the ones
that measure the picker fail on Windows. It includes the end-to-end tests, which start
a resident of their own on Windows and macOS and never reach the one you may have
running. On Linux without a display, put `xvfb-run -a` before it. Three more, only when
you touch what they read:

| You changed | Run |
| :-- | :-- |
| `locales/` | `pnpm run locales` |
| A dependency | `pnpm run lockfiles`, `cargo deny check`, and `pnpm run notices` to rewrite the third-party notices |
| A file in `scripts/` that has a `.test.mjs` | `node --test scripts/<name>.test.mjs` |

## What the checks do

The checks of a pull request from a fork wait for a maintainer to start them,
after every push, so they show as waiting until then. Leave **Allow edits by
maintainers** ticked: a maintainer can then add a test or tidy a detail on top,
without rewriting your commits or your authorship.

A pull request from a fork that changes `.github/`, `scripts/`, `.cargo/`, a
`package.json`, a `pnpm-lock.yaml`, or the settings of the Rust toolchain, a linter or a
formatter also waits for a maintainer to read those files and label it
`ci: read`, again after every push. One that changes `AGENTS.md` is refused.

**These block the merge.** A job your change does not reach is skipped, and that
counts as passed.

- The Rust tests and clippy on Windows and Linux, and the formatting.
- The settings window: lint, build and tests.
- The Markdown, the project's conventions, and the title and commit subjects.
- Coverage has to run on Linux; no percentage is asked of a fork.
- The Windows installer builds.
- The licences of the dependencies and the third-party notices.
- The CLA, the open issue, and the `ci: read` label where it applies.

What needs a Mac (its tests, its coverage and the bundle) runs on `main` once the change
is merged, so a pull request shows those jobs as skipped or not at all.

**These only inform**, though a maintainer reads them before merging: the `.deb`
and `.rpm` packages, the **Locales** check, **Mentions**, and new security
advisories on a dependency.

SonarCloud is skipped on a pull request from a fork: the analysis runs on `main`
once it is merged. Mutation testing does not run on pull requests: a sweep of the
whole tree measures it twice a week. `cargo mutants -p <crate>` and
`pnpm --dir app run mutants --inPlace` run it on your machine.

If you have only one system, say so in the pull request: CI covers Windows and Linux
before the merge, and macOS after it.

## Style and tests

**Comments default to none.** Write one only where a future reader would be
surprised without it: a hidden constraint, a workaround, a subtle invariant. One
line, never to narrate the code, and no `TODO`.

- **Descriptive names**, in English, in code and comments alike.
- **Business logic lives in `crates/linkunbound-core`.** It depends on neither Tauri
  nor any platform API.
- **The core and the platform crate never print or panic.** The picker inherits the
  output as garbage, and a panic reaches the person as a picker that never came.
- **A system `cfg` belongs in a platform folder**, never in shared code.
  `.github/system-cfg.txt` counts the ones left in tests, and only goes down.
- **`unsafe` is denied**, except in the files `scripts/rules.sh` lists.
- **No source file grows past 1500 lines.**
- **Every text of the interface lives in `locales/`**, in English and in neutral
  Spanish. `.github/not-this-spanish.txt` holds the words the Spanish may not use.
- **Every refusal the settings backend returns is a key**, and a test fails when a
  key has no sentence.

A fix carries a test that fails without it, where it can have one. When you mean to
change what the settings window receives or what it leaves on disk, rewrite the
fixtures with `UPDATE_IPC_FIXTURES=1` or `LINKUNBOUND_BLESS=1` before
`cargo test -p linkunbound-settings`, and review the diff.

## Commits, branches and titles

One line in English and nothing under it:

```text
type(scope): the concrete change
```

- **Types:** `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`,
  `ci`, `chore` or `revert`. The scope is optional.
- **At most 112 characters.** The pull request's title follows the same rule,
  because the squash keeps it as the subject on `main`, and GitHub adds its
  number after it: 120 with that.
- **No body and no trailers**: no `Co-authored-by`, no `Signed-off-by`.
- **Branches** are `kind/what`, in lowercase, where the kind is one of the types
  above, `hotfix` or `release`.

The pull request's description is yours: the squash leaves it out of the history.

**Signing commits is optional.** GitHub signs the squash when it lands on `main`.
To see yours as **Verified**, follow
[GitHub's guide](https://docs.github.com/en/authentication/managing-commit-signature-verification/signing-commits).

### Hooks

`pnpm install` at the root points git at `hooks/`. None of them runs the suite, clippy or
a build: those belong to CI.

- `pre-commit` runs `scripts/rules.sh`, checks the branch name, the Rust formatting
  and biome, and reminds you of `pnpm run notices` when a lockfile is staged alone.
- `commit-msg` checks the subject, and refuses lines under it.
- `pre-push` runs the conventions again, and checks the branch name on the remote and
  every subject you are about to send. On a release tag it also asks for that
  version's entry in `app/src/news.json`.

## What stays out of the repository

A pull request carries the change and nothing about how it was made:

- No configuration for your own tools: editor or IDE settings, instruction files
  or folders that your tools read, local server settings.
- No working notes: plans, audits, task lists, migration write-ups.

Keep them out with your global gitignore or `.git/info/exclude`, not with this
repository's `.gitignore`. What the project shares on purpose (`AGENTS.md`,
`.editorconfig`, `rust-toolchain.toml`, `rustfmt.toml`, `.cargo/`, `hooks/`) is
already here.

## Translations

You do not need to code: a language is a folder of JSON files in `locales/`, edited
and sent from the GitHub website. Start from a
[translation issue](https://github.com/rgment-dev/LinkUnbound/issues/new/choose), so
nobody does the same language twice, and follow the
[translation guide](TRANSLATING.md) step by step.

Repository documentation stays in English only, without copies such as
`README.<lang>.md`.

## License and CLA

TaBear is released under the GPL-3.0 and offered under separate [commercial
terms](COMMERCIAL.md) to organisations that cannot comply with it. Because of that
dual model, every contributor signs the [CLA](CLA.md) once before their work can be
merged.

**You keep the copyright on your work.** The CLA is a licence you grant, not a
transfer of ownership.

The first time you open a pull request, a bot asks you to sign. Reply there,
yourself, with exactly:

```text
I have read the CLA Document and I hereby sign the CLA
```

Every later pull request from the same account is covered, unless a later version
of the CLA needs a new signature; the bot asks for it then.

**Code in an issue or in a review suggestion counts too.** The bot only watches
pull requests, so those routes reach the codebase without passing it. If you
have not signed, keep such snippets to a description of the fix rather than the
patch itself, and a maintainer will write it.

If what you send includes something you did not write, or something a tool
reproduced from someone else's work, say what it is and under what licence.

**In return, the project commits that:**

- The community edition stays available under the GPL-3.0.
- Your contribution is never removed from the open source project to make it
  exclusive to a commercial edition.
- Your authorship is preserved; history is not rewritten to erase it.
- No release already published is ever retroactively withdrawn.

If you would rather not sign, you can still use TaBear, report bugs, request
features, discuss design, package it and fork it under the GPL-3.0. Only merging
into this repository requires the agreement.

## Code of Conduct, security and questions

- Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).
- Do not open a public issue for a vulnerability: see [SECURITY.md](SECURITY.md).
- Questions, ideas and bugs all go in the
  [issues](https://github.com/rgment-dev/LinkUnbound/issues/new/choose).
- For sensitive matters, write to <rgdevment@tisty.app>.

## Architecture

Two binaries, one package:

- `linkunbound-shell` is the resident: the tray or menu bar, the picker and the
  notice. The system runs it for every link, and a second copy hands its link to the
  one already running and exits.
- `linkunbound-settings` is the settings window, opened on demand. The resident also
  sends it on errands with no window: `--look` asks the feed, `--update` installs.

The resident never registers TaBear with the system: that belongs to the installer
and the settings window.

```text
crates/
  linkunbound-core/      # Pure Rust: URLs, rules, browsers, preferences, the update feed
  linkunbound-platform/  # What the core's callers ask of any system: folders, launching, local files
  linkunbound-win/       # Windows: registration, detection, icons, start-up, the Win32 calls
  linkunbound-mac/       # macOS: Launch Services, Apple Events, icons, login item (objc2)
  linkunbound-linux/     # Linux: desktop entries, portals, Wayland and X11, tray, detection
  linkunbound-shell/     # The resident
    ui/looks/            # The picker's looks, in Slint
    src/platform/        # One folder per system, behind the same contracts
app/
  src/                   # The settings window, in React
  src-tauri/             # Its Tauri side: commands, health, updates, the Store, the installers
locales/                 # Every text, one folder per language
vendor/                  # Patched copies of three crates; vendor/README.md says why
```

**Windows.** A named pipe of the user's own session links second instances to the
resident, and holding its name is what keeps a second resident from starting. The
installer writes TaBear's ProgId, `RegisteredApplications`, `StartMenuInternet` and
the `linkunbound` URL scheme; the settings window re-points them when the install
moves, and never recreates what the person took away. The final choice is Windows'
own, in `UserChoice`, which no application may write and which outlives an
uninstall: one that names our ProgId counts only while that class still exists.

**macOS.** The bundle's `CFBundleExecutable` is the resident, so Launch Services
starts it, or talks to the running copy, for every link. Links, documents, launches
and reopens arrive as Apple Events (`GURL`, `odoc`, `oapp`, `rapp`), never on the
command line, and the launch event says whether the session started TaBear as a login
item, which keeps the settings window closed at sign-in. A Unix socket carries links
handed over from a terminal. Registration goes through
`NSWorkspace.setDefaultApplication`, which the system confirms with its own prompt;
the previous browser is remembered and gets the links back on unregistering. Login
items use `SMAppService`. Browsers start through `open`, so each answers for its own
permissions. The web document types are declared as an alternate opener, so an
`.html` keeps opening where it did until the person chooses. The app is an
`LSUIElement`: it lives in the menu bar and not in the Dock.

**Linux.** The desktop runs the resident from its desktop entry, with the link on the
command line, and a Unix socket hands it to the copy already running. Becoming the
default browser goes through `xdg-settings` and `xdg-mime`, and writes
`mimeapps.list` directly when those do not take; the previous browser is kept behind
TaBear's entry. Starting with the session asks the Background portal, or writes an
XDG autostart file when the portal cannot take it. The tray is a StatusNotifierItem. On Wayland
the global shortcut goes through the GlobalShortcuts portal and the compositor places
the picker; only a real X11 session tells where the pointer is.
