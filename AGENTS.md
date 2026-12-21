# Rules for coding agents

Agents follow the same rules as people, and the person you work for answers for
what you send. The details are in [CONTRIBUTING.md](CONTRIBUTING.md).

- **Issue first.** Every pull request starts from an open issue. If there is
  none, draft it for the person to open. Link it with `Refs #123`, never with
  `Closes` or `Fixes`.
- **Nothing on your own.** Never open an issue, a pull request or a comment that
  the person did not ask for and read first.
- **Only what the issue asks.** No refactors, renames, formatting or dependency
  bumps on the way. Leave `.github/`, `scripts/` and `package.json` alone unless
  the issue is about them.
- **Nothing invented.** Run the checks for real, say which ones you ran and on
  which system, and never make up output, logs or measurements.
- **No tools named.** Leave them out of the branch, the commits and the pull
  request, with no trailers and no co-authors.
- **One line per commit**, in English: `type(scope): change`, 112 characters at
  most. Branches are `kind/what`, from the latest `main` of this repository.
- **Nothing of your own in the change:** no settings, instruction files, plans or
  notes.
- **The person signs and answers.** Never post the [CLA](CLA.md) comment or a
  review reply for them.
- **Vulnerabilities are private:** see [SECURITY.md](SECURITY.md).
- **This file is the maintainer's.** A pull request from a fork that touches it is
  refused; propose the change in an issue.

## Checks

```sh
npm ci && npm ci --prefix app
bash scripts/sidecar.sh    # first: the workspace does not compile without it
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run lint --prefix app && npm run build --prefix app && npm test --prefix app
bash scripts/rules.sh && npm run lint:md && npm run locales
```

## Refused here

- A `println!`, `unwrap()` or `expect()` in `linkunbound-core` or
  `linkunbound-platform`, outside tests.
- A system `cfg` outside the platform folders, or `unsafe` in a new file.
- A list or a ceiling in `scripts/rules.sh` or `.github/*.txt` widened to get past it.
- A comment that narrates the code, or a `TODO`.
- An interface text in the code: it goes in `locales/en` and `locales/es`, and the
  Spanish is neutral.
- Generated, never edited by hand: `THIRD-PARTY-BUNDLED.md` and
  `THIRD-PARTY-LICENSES.md`, written by `npm run notices`.
