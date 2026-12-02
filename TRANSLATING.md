# Translating LinkUnbound

You can bring LinkUnbound to your language, or fix a translation that reads
wrong, **without writing any code**. A translation is one text file, and you can
edit it and send it from the GitHub website. It takes an afternoon at most, and
you can stop halfway: what is not translated simply shows in English.

---

## What you need

- A free [GitHub account](https://github.com/signup).
- The language you want to translate into, and a bit of patience.

You do not need to install anything.

---

## The file

Every language is one file in the [`locales`](locales) folder, named after the
language code: `es.json` for Spanish, `pt-BR.json` for Brazilian Portuguese.
Find your code in the
[list of language tags](https://en.wikipedia.org/wiki/IETF_language_tag#List_of_common_primary_language_subtags);
a plain two-letter code (`de`, `fr`, `it`) is right unless your language needs a
regional version.

[`locales/en.json`](locales/en.json) is the reference: every other language is
a copy of it with the words changed. A new file in `locales` adds the language
to the picker in Settings; nothing else is needed.

Inside, each line looks like this:

```json
"save": "Save",
```

The left side (`"save"`) is the **key**, the app's name for that text. The right
side (`"Save"`) is the **value**, the text a person reads. **You translate the
values and only the values.**

```json
"save": "Guardar",
```

### Rules

1. **Leave the keys exactly as they are.** If a key changes, the app no longer
   finds the text.
2. **Keep the quotes, commas and braces.** Each line ends with a comma, except
   the last one in its group. Do not add or remove any.
3. **Keep every `{{name}}` as it is.** Those are blanks the app fills in with a
   browser name, a number or an address. Translate the words around them and
   put the blank where it reads naturally in your language:

   ```json
   "opening": "Opening {{browser}}"
   ```

   becomes, for example, `"opening": "Abriendo {{browser}}"`. Do not translate
   what is inside the braces and do not delete it.
4. **`meta.name` is the name of your language, written in your own language**:
   `Español`, `Deutsch`, `Português (Brasil)`. It is what the language picker
   shows.
5. **Plurals.** Some texts come in two forms, ending in `_one` and `_other`:

   ```json
   "profiles_one": "{{count}} profile",
   "profiles_other": "{{count}} profiles",
   ```

   The app picks the form by the number. Write the text for exactly one in
   `_one` and for any other number in `_other`. Some languages need more forms
   (`_few`, `_many`, `_zero`, `_two`); if yours does, add them next to these,
   named in the same way. They are
   [listed per language here](https://www.unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html).
6. **You can leave texts untranslated.** Delete the whole line, or leave it in
   English. Anything missing falls back to English, so a half-done translation
   already works and can be finished later by you or someone else.
7. **Keep it short.** The text sits inside buttons and small windows. If your
   translation is much longer than the English, prefer a shorter wording.
8. **Use one neutral register**, the way a program would speak to anyone, with no
   slang and no regional words.

The release notes inside the app (`app/src/news.json`) stay in English and
Spanish; a new language does not have to translate them.

---

## Send it from the GitHub website

### A new language

1. Open [`locales/en.json`](locales/en.json) and copy its whole text with the
   copy button above the file (the two overlapping squares).
2. Go back to the [`locales`](locales) folder and choose **Add file → Create new
   file**.
3. In the name box type `locales/` followed by your code and `.json`, for
   example `locales/de.json`.
4. Paste the text, change `meta.name` and translate the values.
5. Press **Commit changes…**. In the box that opens, write a short title such as
   `feat(i18n): add German` and choose **Create a new branch for this commit and
   start a pull request**. Press **Propose changes**.
6. On the next page, check the title and press **Create pull request**.

GitHub will ask to fork the project the first time; accept, it is how a
contribution from a person outside the project works.

### A correction

1. Open the file in [`locales`](locales) that you want to fix.
2. Press the pencil icon (**Edit this file**) at the top right.
3. Change the values that read wrong, and nothing else.
4. Press **Commit changes…**, write a short title such as
   `fix(i18n): correct the German wording of the update notice`, choose **Create
   a new branch for this commit and start a pull request**, and press **Propose
   changes**, then **Create pull request**.

If you would rather talk first, or you are not sure a text is wrong, open a
[translation issue](https://github.com/rgdevment/LinkUnbound/issues/new/choose)
instead.

### The first time you contribute

Every contributor signs a one-time agreement ([CLA](CLA.md)). A bot comments on
your pull request with the sentence to reply with; it takes a minute, and your
translation stays yours (you keep the copyright).

---

## What the checks say

When you open the pull request, the **Locales** check reads every file in
`locales`. If something is wrong, it marks the file and the line in the **Files
changed** tab of your pull request, and the **Checks** tab lists every message.
Fix it by pressing the pencil on the file in your pull request: the check runs
again on its own. Each message names the key and the line, and says what to do.

| It says | What it means | What to do |
| :-- | :-- | :-- |
| `The file is not valid JSON.` followed by a hint | A quote, comma, brace or backslash is missing or extra, so the file cannot be read. The hint says which: «a comma is missing at the end of this line», «a comma after the last item of a section», «a text starts here but its closing quote (") is missing», «a curly quote was found», «single quotes are not allowed», «a note (// or /* */) was found». | Go to the line it names and fix that one thing. Texts go between plain double quotes `"`, and every line but the last in its section ends with a comma. |
| `“…” does not exist in en.json (probably a typo in the key).` | You changed a key, or kept one that no longer exists. It may add `Did you mean “…”?`. | Put the key back as in `en.json`, or delete the line. Keys cannot be added or renamed in a translation. |
| `“…” is missing {{name}}. The English text has …` | A text lost, renamed or translated one of its blanks. | Copy the `{{name}}` from the English text into your translation, spelled exactly the same. |
| `“…” has {{name}}, which English does not use` | A text has a blank the English does not have, often a spelling slip. | Delete it, or fix the spelling to match the English one. |
| `has a lone { or }` or `a variable is one word like {{appName}}` | A brace was left over, or a blank was written with a space or an empty `{}`. | Write blanks with two braces and the name, as in the English text. |
| `“meta” needs a “name” …` or `“meta.name” must be a text …` | The language has no name for the picker. | Fill in `meta.name` with your language's name, written in that language. |
| `The file name “….json” is not a language code.` | The file is named wrongly. It may add `Did you mean “….json”?`. | Rename the file as `es.json`, `fr.json` or `pt-BR.json`: language in lowercase, region in capitals after a dash. |
| `The key “…” appears twice in the same section.` | A line was pasted twice. | Keep only one of them. |
| `is a section in en.json` / `is a text in en.json` | A text became a section or the other way round, usually after deleting a brace. | Make it look like `en.json`. |
| `holds a number` (or a list, or true or false) | A value is not a text between quotes. | Put it between quotes. |

Two things are **not** errors:

- **Missing texts.** The check counts how much is translated (`40% translated`)
  and lists what still shows in English as a warning. A translation with gaps is
  accepted.
- **Notes** such as `is a plural form (“few”) that “de” does not use, so it is
  ignored`: you wrote a plural form your language has no need of. It does no
  harm; leave it or delete it.

You can run the same check on your computer before sending, if you have Node
installed and the project downloaded:

```sh
npm run locales
```

If a message is unclear, leave a comment on your pull request and a maintainer
will help.

---

## Rules for the pull request

- **One language per pull request**, and only files in `locales`.
- Keep the title in English, in the form `feat(i18n): add German` or
  `fix(i18n): correct the German wording of the update notice`: it becomes the
  line in the project's history.
- The description can be short, and in English or in the language you are
  translating. Say what you translated and, for a correction, what read wrong.
- **Do not put configuration or notes of any tool** in the pull request, only the
  translation.
- Your translation is released under the project's licence; see
  [License and Rights](CONTRIBUTING.md#license-and-rights).

Thank you. A translation is the most useful thing a person who does not code can
give to LinkUnbound.
