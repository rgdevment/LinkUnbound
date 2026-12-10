# Assets

The images drawn for tabear that the build does not use: the Microsoft
Store listing, promotional art, the GitHub social preview and screenshots for
the README and the wiki. The images the application ships with live next to the
code that reads them, in `app/src-tauri/icons/` and `app/src/assets/`.

| Folder | What it holds | Where it goes |
| --- | --- | --- |
| `store/screenshots/` | The Microsoft Store screenshots, one set per language | The Store listing, the README and the wiki |
| `promo/` | Box art, hero and poster | The Store listing and press |
| `social/` | The repository's social preview, in two colours | GitHub settings and the top of the README |
| `sources/ui/` | The real app panels the drawn images frame | `render.py` |
| `templates/` | The style and the English and Spanish copy of the drawn images, and `hero.html`, the cover's scene | `render.py`, `hero.mjs` |
| `screenshots/` | The drawn cover in motion, `picker-hero-<lang>.webp`, and real captures of the picker looks and Settings pages taken on Windows with real browsers | The README and the help in `docs/help` |

## Drawing them

Every Store screenshot but `02` and `06`, the promo art and the social previews come from `render.py`, which frames the panels in `sources/ui/` with the icon, the wordmark and the mascot:

```sh
python resources/assets/render.py Nunito[wght].ttf [part of a file name ...]
```

It needs Chrome and the Nunito variable font (OFL), the same one `resources/icons/wordmark.py` reads. Change the words in `templates/copy.json` and the look in `templates/style.css`, then render again.

## Store screenshots

`store/screenshots/en/` and `store/screenshots/es/` each hold seven
1920×1080 images, named `<order>-<subject>.png` in their own language and in
the same order: the picker, its two looks, rules, browsers, settings, privacy
and the closing card. The wiki links to them on `main`, so renaming one means
updating the wiki in the same change.

## Mascot

tabear's sources are in `resources/mascot/`: `tabear-head.svg` in
colour and `tabear-head-mono.svg` in one ink. `app/src/assets/tabear.svg`
is the copy the window shows in About.

## Cover

`screenshots/picker-hero-en.webp` and `picker-hero-es.webp` are drawn, not captured: `templates/hero.html` lays out the chat, the picker in the Tabear look and the bear, and `hero.mjs` steps it through its six-second loop in headless Chrome and packs it as a lossless animated WebP with ffmpeg:

```sh
node resources/assets/hero.mjs [en|es]
```

Add `--still=<ms>` for a single PNG of one moment, written to the system temp folder unless `--out=<dir>` says otherwise. The browser icons in it are simplified drawings, not the browsers' own logos.
