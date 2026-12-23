# How to help

TaBear is made by one person in their spare time. Every kind of help counts, and most of it needs no code.

## Use it and tell us

- **Report a bug**: [open an issue](https://github.com/rgdevment/LinkUnbound/issues/new). A [diagnostic report](Troubleshooting#putting-together-a-report) attached saves a lot of back and forth.
- **A browser it doesn't detect**, or a private-window switch it doesn't know: say which, with its version and system.
- **Ideas**: what you wish a browser picker did. [Share an idea](https://github.com/rgdevment/LinkUnbound/issues/new?template=idea.yml), or [ask a question](https://github.com/rgdevment/LinkUnbound/issues/new?template=question.yml) when something is unclear.
- **Security problems**: privately, as described in [SECURITY.md](https://github.com/rgdevment/LinkUnbound/blob/main/SECURITY.md), never in a public issue.

## Spread the word

There's no telemetry and no advertising, so people only find TaBear when someone recommends it. A star on [GitHub](https://github.com/rgdevment/LinkUnbound), a rating in the [Microsoft Store](https://apps.microsoft.com/detail/9N9F7C8Q43KC), or a mention to a colleague who juggles browsers all help.

## Support the work

TaBear is free and will stay free. If it saves you an annoyance a day:

- [Sponsor on GitHub](https://github.com/sponsors/rgdevment)
- [Buy me a coffee](https://buymeacoffee.com/rgdevment)

If you can't or don't want to, that's completely fine.

## Translate

You don't need to code. A language is a folder, `locales/<code>/`, that copies `locales/en/`; you translate the texts inside and send it from the GitHub website. What you leave untranslated shows in the base language or in English. The step by step is in [[Translating]].

## Write code

TaBear is a Cargo workspace (Rust) plus a React settings window on Tauri:

| Folder | What's in it |
| :-- | :-- |
| `crates/linkunbound-core` | Pure Rust: URLs, rules, browsers, preferences, the update feed. No platform APIs |
| `crates/linkunbound-platform` | What the rest asks of any system: folders, launching, local files |
| `crates/linkunbound-win` | Windows: registration, detection, icons, startup |
| `crates/linkunbound-mac` | macOS: Launch Services, Apple Events, icons, login item |
| `crates/linkunbound-linux` | Linux: desktop entries, portals, Wayland and X11, tray |
| `crates/linkunbound-shell` | The resident: the Slint picker and notice, tray, single instance |
| `app/` | The settings window (React) and its Tauri side |

Quick start:

```sh
git clone https://github.com/rgdevment/LinkUnbound.git
cd LinkUnbound
pnpm install && pnpm --dir app install
bash scripts/sidecar.sh
cd app && pnpm run tauri dev
```

Every pull request starts from an open issue: [open one](https://github.com/rgdevment/LinkUnbound/issues/new/choose) or pick one, and write `Refs #123` in the description with its number. Before opening it:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace    # cargo install cargo-nextest --locked
bash scripts/rules.sh
pnpm --dir app run lint && pnpm --dir app test
```

Branch from the latest `main`, as `kind/what`. Commit subjects follow Conventional Commits. The first pull request asks you to sign a one-time [CLA](https://github.com/rgdevment/LinkUnbound/blob/main/CLA.md); you keep the copyright on your work.

Everything else (what each system needs, architecture, conventions, the hooks) is in [CONTRIBUTING.md](https://github.com/rgdevment/LinkUnbound/blob/main/CONTRIBUTING.md).

## Improve this wiki

Found something wrong, unclear or missing here? Open an issue in the main repository and say which page.
