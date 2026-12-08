# Contributing to tabear

Thank you for considering contributing to **tabear**. Whether it's your first open source contribution or you're experienced — everyone is welcome.

---

## Philosophy

**tabear** is a personal project shared with the community. It was created by a single developer ([@rgdevment](https://github.com/rgdevment)) to solve a daily frustration: choosing which browser opens a link shouldn't require a computer science degree.

There is no premium version and no feature is ever held back: what you install is the whole application. tabear is free software, built for and shared with the community.

It is also dual licensed. Anyone who wants to redistribute it inside a product of their own needs [separate terms](COMMERCIAL.md) — that is what funds the time spent on it, and it never comes at the expense of the free edition.

We believe in:

- **Simplicity** — Features that matter, no bloat.
- **Privacy first** — Your data stays local, always.
- **Performance** — Lightweight and fast. The picker should feel instant.
- **Collaboration** — We build together.

---

## How Can I Contribute?

### Share Feedback

- **Use the app** — The most valuable feedback comes from real users.
- **Report issues** — If something doesn't work, [let us know](https://github.com/rgdevment/LinkUnbound/issues).
- **Suggest improvements** — Have an idea? [Open an issue](https://github.com/rgdevment/LinkUnbound/issues/new/choose).

### Report Bugs

1. Search [existing issues](https://github.com/rgdevment/LinkUnbound/issues) first.
2. If it's new, open an issue with:
   - Clear description of the problem
   - Steps to reproduce
   - tabear version and OS version (Windows 10/11 or macOS)
   - Screenshots if applicable

### Contribute Code

**Before you start.** You need the Rust toolchain (rustup reads
`rust-toolchain.toml`), Node 22 or newer, and Bash (Git Bash on Windows) for
the scripts. Building for each system has its own
[requirements](#requirements).

**Something large?** Open an [issue](https://github.com/rgdevment/LinkUnbound/issues/new/choose)
first, so nobody builds what would not be merged.

1. **Fork** the repository, and add this one beside it as `upstream`
   (`git remote add upstream https://github.com/rgdevment/LinkUnbound.git`).
2. **Create a branch** from its `main`, named `kind/what`
   (`git fetch upstream && git checkout --no-track -b feat/my-improvement upstream/main`).
3. **Make your changes** following the [style guide](#style-guide).
4. **Run what CI runs:**

   ```sh
   npm ci && npm run lint:md                 # the root: installs the hooks, lints the prose
   bash scripts/rules.sh
   bash scripts/commits.sh upstream/main..HEAD
   bash scripts/sidecar.sh                   # the settings window carries the resident; build it first
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cd app && npm ci && npm run lint && npm run build && npm test
   ```

5. **Push** the branch to your fork (`git push -u origin feat/my-improvement`)
   and **open a Pull Request** to `main`. Say what changes for the person using the
   app, how you tested it and on which system, and what you could not test.
   tabear runs on Windows and macOS: if you have only one, say so and CI
   covers the other.

   When you open the pull request, leave **Allow edits by maintainers** ticked
   so a maintainer can add a test or tidy small details with a new commit on
   top, without rewriting your commits or touching your authorship, sparing you
   another round over minor things.

   The checks wait for a maintainer to start them, on every pull request and
   after every push to it. A pull request that changes `.github/`, `scripts/`,
   a `package.json` or a `package-lock.json` also waits for a maintainer to
   read those files and label it `ci: read`, again after every push.

   Mutation testing does not run on a pull request: a sweep of the whole tree
   measures it twice a week, and `cargo mutants -p <crate>` or
   `npm run mutants --prefix app -- --inPlace` run it on your machine. The
   SonarCloud check is skipped on a pull request from a fork, because the
   analysis runs on `main` once the change is merged.

### Translate

You do not need to code to translate tabear: a language is a folder
of JSON files in `locales/`, edited and sent from the GitHub website. The
[translation guide](TRANSLATING.md) walks through it step by step, and the
[localization section](#adding-a-translation) below says where the words live.
Repository documentation stays in English only, without translated copies such
as `README.<lang>.md`.

### Improve Documentation

Found something confusing? Missing information? PRs welcome.

---

## Architecture

Two binaries, one package:

- `linkunbound-shell` → the resident: tray or menu bar, the picker, the notice; Windows and macOS run it for every link, and a second copy hands its link to the one already running and exits
- `linkunbound-settings` → the settings window, opened on demand, and the errands the resident sends it on with no window (`--look` asks the feed, `--update` installs)

**Windows.** A named pipe of the user's own (`linkunbound-<user>.sock`) links second instances to the resident, and holding its name is what keeps a second resident from starting. The installer writes the app's own ProgId, `RegisteredApplications` and `StartMenuInternet` keys, and the `linkunbound` URL scheme other applications send links through; the settings window re-points them when the install moves and never recreates what the person took away; Windows itself owns the final choice through `UserChoice`, which no application may write, and which outlives an uninstall: a `UserChoice` naming our ProgId counts as ours only while that class still exists.

**macOS.** The bundle's `CFBundleExecutable` is the resident, so Launch Services starts it — or talks to the running copy — for every link. Nothing arrives on the command line: links, documents, launches and reopens come in as Apple Events (`GURL`, `odoc`, `oapp`, `rapp`) — `linkunbound://` among the links, declared in `Info.plist` beside `http` and `https` — and the launch event says whether the session started the app as a login item, which is what keeps the settings window closed at sign-in. A Unix socket under `~/Library/Application Support/LinkUnbound/` carries links handed over from a terminal. Default-browser registration goes through `NSWorkspace.setDefaultApplication` for `http`, `https` and the web document types, which the system confirms with its own prompt; the browser that held the links before is remembered and gets them back on unregistering. Login items use `SMAppService`. A browser is started through `open` either way — plainly for a bare link, as an instance of its own when a private window or a profile rides along — so Launch Services starts it and it answers for its own permissions rather than for tabear's. The web document types are declared as an alternate opener: double-clicking an `.html` keeps opening wherever it did until the person chooses. The app runs as `LSUIElement`, so it lives in the menu bar instead of the Dock, and the picker floats above every Space, full-screen apps included.

---

## Project Structure

tabear is a Cargo workspace. Two binaries ship in one package: the
resident, which owns the tray, the picker and the notice, and the settings
window, which opens on demand.

```text
LinkUnbound/
  crates/
    linkunbound-core/     # Pure Rust: URLs, rules, browsers, preferences, the update feed
    linkunbound-win/      # Windows: registration, detection, icons, start-up, the Win32 calls
    linkunbound-mac/      # macOS: Launch Services, Apple Events, icons, login item (objc2)
    linkunbound-linux/    # Linux: what the adapters ask the desktop, every answer still a stub
    linkunbound-shell/    # The resident: Slint picker and notice, tray, single instance
      ui/shell.slint      # The picker in its two looks, and the notice
      examples/preview.rs # The picker on its own, for design work
  app/
    src/                  # The settings window, in React
    src-tauri/            # Its Tauri side: commands, health, updates, the Store
      capabilities/       # What the front end is allowed to call
      nsis/hooks.nsh      # The Windows installer's hooks (1.x removal, registration)
      msix/               # The Store package manifest
  scripts/                # sidecar.sh builds the resident for the bundler; bundle-texts.mjs its texts from locales/; third-party.mjs the notices
  .github/workflows/      # ci, rules, bundle, release, feed, mutants-sweep
```

**Key conventions:**

- Business logic lives in `crates/linkunbound-core`. It depends on neither
  Tauri nor any platform API, and CI enforces that each crate builds alone.
- The core never prints. The picker would inherit the output as garbage.
- `unsafe` is forbidden workspace-wide. The platform crates declare
  `allow(unsafe_code)` in a short list of audited files, and CI fails when it
  appears anywhere else.
- The resident never writes the registry or Launch Services. Registration is
  the installer's and the settings window's.
- Every refusal the settings backend returns is a catalogue key, and a test
  fails when a key has no sentence in both languages.
- Four consecutive comment lines are prose and fail the build.

---

## Development Setup

### Requirements

- [Rust](https://rustup.rs), at the version `rust-toolchain.toml` pins, with
  `rustfmt` and `clippy`
- [Node.js](https://nodejs.org) 22 or newer
- Bash for the scripts and the hooks: Git Bash on Windows
- For Windows builds: Windows 10/11, Visual Studio 2022 (Desktop development
  with C++) and the WebView2 runtime, which ships with Windows 11
- For macOS builds: macOS 13 (Ventura) or newer with Xcode 15+

### Getting Started

```sh
git clone https://github.com/rgdevment/LinkUnbound.git
cd LinkUnbound
npm ci
npm ci --prefix app
```

### Running

The settings window bundles the resident as a sidecar, so the resident is
built first; without it the Tauri build stops at once.

```sh
bash scripts/sidecar.sh          # builds the resident into app/src-tauri/binaries/
cd app && npm run tauri dev      # the settings window, with hot reload
```

The resident on its own: `cargo run -p linkunbound-shell -- https://example.org`
opens the picker for that link; `cargo run -p linkunbound-shell --example preview`
opens it with sample rows and no resident (`--sheet`, `--light`, `--twelve`,
`--update`, `--stage=getting`, `--notice` show the other states).

Build a release with `npm run tauri build` from `app/`, never with
`cargo build` alone: the latter does not rebuild the front end and produces a
binary whose window opens empty. A debug settings binary is a console
application and dies with the console it was started from.

### Common Commands

| Command                                      | What it does                                   |
| :------------------------------------------- | :--------------------------------------------- |
| `cargo fmt --all`                            | Format the Rust sources                        |
| `cargo clippy --workspace --all-targets -- -D warnings` | Lint the Rust sources                          |
| `cargo test --workspace`                     | Run the Rust tests                             |
| `cargo deny check`                           | Audit licences and advisories                  |
| `npm run lint --prefix app`                  | Lint and format the front end                  |
| `npm test --prefix app`                      | Run the front-end tests                        |
| `npm run lint:md`                            | Lint the Markdown                              |
| `npm run notices`                            | Rewrite THIRD-PARTY-BUNDLED.md from the lockfiles |
| `npm run lockfiles`                          | Refuse a package that is not its own registry tarball, or that runs a script when installed |
| `cargo mutants -p <crate>`                   | Hunt for mutants the tests miss                |
| `npm run mutants --prefix app -- --inPlace`  | The same, for the front end                    |

---

## Style Guide

- **Modern Rust** — edition 2024, and let the type system carry the invariants.
- **Descriptive names** — code should read like prose.
- **No comments** — write one only where a future reader would be surprised
  without it: a hidden constraint, a workaround, a subtle invariant. One line.
- **No comment prefixes** — no `TODO`, `NOTE`, `FIX`.
- **English everywhere** in code, identifiers and comments.
- **KISS** — keep it simple.

### Commits and the checks that run before them

Subjects follow [Conventional Commits](https://www.conventionalcommits.org/)
(`feat:`, `fix:`, `docs:`, `ci:`…), on one line with nothing under it, at most 112
characters: a subject can become the squash title, and GitHub ends that with the
pull request's number. A squash keeps only that title, number included, so it is
held to the same shape, at most 120. The pull request's description is yours: the
squash leaves it out of the history.

**Signing commits (optional).** Signing commits with an SSH, GPG or S/MIME
key is optional on pull requests — GitHub signs the squash commit when it
lands on `main`. If you like your commits to show as **Verified** on your
profile, use a key signature (`-S`), never a `Signed-off-by` or
`Co-authored-by` trailer (commits carry no trailers and nothing under the
subject line).

To sign with the SSH key you already push with, add it to GitHub once more as a
**Signing key** (**Settings → SSH and GPG keys**) and tell git to use it, or
use GPG or S/MIME as described in
[GitHub's guide](https://docs.github.com/en/authentication/managing-commit-signature-verification/signing-commits):

```sh
git config --global gpg.format ssh
git config --global user.signingkey ~/.ssh/id_ed25519.pub
git config --global commit.gpgsign true
```

A branch is named `kind/what`, in lowercase, where the kind is one of the commit
types above, `hotfix` or `release`, as in `feat/picker-tiles`. Its name is public
from its first push and stays in its pull request after that.

`scripts/rules.sh` holds the conventions a person can break in a second: four
lines of comment in a row, a file grown past what anybody reads through, Spanish
where the code should be English or Spanish that is not neutral, the core
printing to a terminal the picker inherits or panicking where it should answer,
unsafe outside the files audited for it, and a system `cfg` in code outside the
platform folders. `scripts/commits.sh` holds the
shape and the length of a subject, and the shape of a branch name. Run either whenever you like; the `npm ci`
at the root of a fresh clone also points git at `hooks/`, which is the same as:

```sh
git config core.hooksPath hooks
```

That gives you three. `pre-commit` runs the conventions, the name of the branch
being committed on, `cargo fmt --all --check` and biome, in about two seconds,
and reminds you to run `npm run notices` when a lockfile is staged without the
third-party notices. `commit-msg` weighs the subject and refuses lines under it
while the fix is still an `--amend` rather than a rebase. `pre-push` runs the
conventions again, the name each branch takes on the remote and the subjects of
everything you are about to send, and when what you send is a tag it asks
`scripts/news.sh` whether `app/src/news.json` says
what changed in that version: the window Settings opens with after an update is
the only place the app says it. A candidate is exempt, and so is a patch whose
minor release already has its entry, since the window tells that release's news
again. Nothing slower goes in any of them: the suite, clippy and the build belong
to CI.

`.github/oversized.txt` holds every file already past the 1500-line ceiling, and
what is above it only shrinks. `.github/not-this-spanish.txt` holds the words the
Spanish a person reads may not use.

### What stays out of the repository

A pull request carries the change and nothing about how it was made:

- No configuration for your own tools: editor or IDE settings, instruction
  files or folders that your tools read, local server settings.
- No working notes: plans, audits, task lists, migration write-ups.

Keep them out with your global gitignore or `.git/info/exclude`, not with this
repository's `.gitignore`. What the project shares on purpose
(`.editorconfig`, `rust-toolchain.toml`, `rustfmt.toml`, `.cargo/`, `hooks/`)
is already here.

---

## Adding a Translation

Anyone can translate tabear or fix a wording, with no code and nothing to
install. A language is a folder in [`locales/`](locales), and the whole job
happens on the GitHub website:

1. Copy the [`locales/en`](locales/en) folder as `locales/<code>`, with your
   language code as its name (`de`, `fr`, `pt-BR`). It holds `meta.json`, `app/`
   (the Settings window) and `shell/` (the picker, tray, notices, updates and
   report). A new folder adds the language to the picker in Settings.
2. Set `name` in `meta.json` to the name of your language, written in that
   language.
3. Translate the values, never the keys, and keep every `{{name}}` as it is.
   Plurals come as `_one` and `_other`.
4. Every file must exist, but leave out the lines you do not know: they show in
   the base language (`es-CL` falls back to `es`) or in English. A regional
   variant can leave a file as `{}` to inherit all of it.
5. Commit to a new branch and open the pull request from the website. The
   **Locales** check tells you, in plain words and with the line, what to fix.

The [translation guide](TRANSLATING.md) has every step, with the messages the
check can print. To fix a wording, edit the file in that language's folder the same way,
or open a [translation issue](https://github.com/rgdevment/LinkUnbound/issues/new/choose).
Run `npm run locales` to see the same check, and how much of each language is
translated, on your computer.

### In the code

The interface ships in English and Spanish, with automatic detection and an
override under **Application** in Settings. The words live in two catalogues,
one per side of the app:

- `crates/linkunbound-core/src/i18n.rs` — what the resident shows: the
  picker, the notice, the tray, the update strip. Each key carries its Spanish
  and English text side by side.
- `app/src/i18n.ts` — the settings window. One object per language with the
  same keys; a test fails when a key is missing from either.

To add a language, add its column to both catalogues, teach
`Language::of_tag` (Rust) and `spoken` (TypeScript) the locale tag, and open a
pull request. Neutral register, no regional variants: the Spanish is written
for every Spanish speaker at once.

Repository documentation stays in English only, without `README.<lang>.md`
translations.

---

## License and Rights

tabear is released under the **GNU General Public License v3.0
(GPL-3.0)** and offered under separate [commercial terms](COMMERCIAL.md) to
organisations that cannot comply with it. Your contributions are licensed the
same way.

### Contributor License Agreement

Because of that dual model, every contributor signs a one-time
[CLA](CLA.md) before their code can be merged. Offering commercial terms
requires the right to license the whole codebase that way, and that right has
to come from each author explicitly.

**You keep the copyright on your work.** The CLA is a licence you grant, not a
transfer of ownership.

The first time you open a Pull Request, a bot asks you to sign. Reply on that
Pull Request with exactly:

```text
I have read the CLA Document and I hereby sign the CLA
```

That is it — every later Pull Request from the same account is covered.

**Tools are welcome; the author answers for the result.** Write with whatever
helps you: section 4 of the CLA puts the responsibility for what you submit on
you. Commits still carry no trailers, so if a tool adds one, drop it before you
push.

**In return, the project commits that:**

- The community edition stays available under the GPL-3.0.
- Your contribution is never removed from the open source project to make it
  exclusive to a commercial edition.
- Your authorship is preserved; history is not rewritten to erase it.
- No release already published is ever retroactively withdrawn.

Read [CLA.md](CLA.md) for the full text — it is short, and worth the two
minutes before you sign it.

If you would rather not sign, you can still use tabear, report bugs,
request features, discuss design, and fork the project under the GPL-3.0.
Only merging code into this repository requires the agreement.

---

## Code of Conduct

We want this to be a safe and welcoming space for everyone. Everyone
participating follows the [Code of Conduct](CODE_OF_CONDUCT.md).

---

## Security

Do not open a public issue for a vulnerability. See [SECURITY.md](SECURITY.md).

---

## Questions?

- **[Issues](https://github.com/rgdevment/LinkUnbound/issues/new/choose)** — For
  questions, ideas and bugs alike; the project keeps no Discussions.
- **Email** — <rgdevment@tisty.app> for sensitive matters.

There are no stupid questions. If you have doubts, ask. We're here to help.
