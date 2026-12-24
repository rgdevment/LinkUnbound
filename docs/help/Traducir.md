# Traducir TaBear

> Fuente de verdad: [TRANSLATING.md](https://github.com/rgment-dev/LinkUnbound/blob/main/TRANSLATING.md) en el repositorio (en inglés). Esta página dice lo mismo.

Puedes llevar TaBear a tu idioma, o corregir una traducción que suena mal, **sin escribir código**. Una traducción es una carpeta de archivos de texto y la puedes escribir y enviar desde la web de GitHub. Lleva una tarde como mucho, y puedes parar a la mitad: lo que no traduzcas sale en el idioma base o en inglés.

---

## Qué necesitas

- Una [cuenta de GitHub](https://github.com/signup) gratuita.
- El idioma al que quieres traducir y algo de paciencia.

No hace falta instalar nada, y traducir nunca toca el código.

---

## La carpeta

Cada idioma es una **carpeta** en [`locales`](https://github.com/rgment-dev/LinkUnbound/tree/main/locales) con el código del idioma como nombre: `es` para español, `pt-BR` para portugués de Brasil, `es-CL` para español de Chile. Busca tu código en la [lista de etiquetas de idioma](https://es.wikipedia.org/wiki/Etiqueta_de_idioma_IETF); un código de dos letras (`de`, `fr`, `it`) es lo correcto salvo que tu idioma necesite una variante regional.

**Todo el trabajo es: copiar la carpeta [`locales/en`](https://github.com/rgment-dev/LinkUnbound/tree/main/locales/en) como `locales/<tu código>` y traducir lo de dentro.** Una carpeta nueva en `locales` agrega el idioma al selector de Ajustes; no hace falta nada más.

Dentro hay estos archivos:

| Archivo | Qué contiene |
| :-- | :-- |
| `meta.json` | El nombre de tu idioma, escrito en tu idioma (`"name": "Deutsch"`). Es lo que muestra el selector de idioma. |
| `app/settings.json` | La ventana de Ajustes. El archivo más grande. |
| `app/settings.macos.json` | Los mismos textos de Ajustes, con la redacción para macOS. |
| `shell/picker.json` | El selector: la ventana que se abre con un enlace. |
| `shell/tray.json` | El menú de la bandeja (barra de menús). |
| `shell/notices.json` | Avisos y mensajes de la app. |
| `shell/update.json` | Mensajes de actualización. |
| `shell/report.json` | La ventana del informe de problemas. |

Un archivo con nombre `<nombre>.<plataforma>.json`, como `settings.macos.json`, es una variante: repite algunas claves de `<nombre>.json` con la redacción para ese sistema, y solo esas. Tradúcelo como los demás.

La carpeta [`en`](https://github.com/rgment-dev/LinkUnbound/tree/main/locales/en) es la referencia: si luego se agrega un archivo ahí, todos los idiomas reciben el mismo.

**Todos los archivos deben existir** en tu carpeta, aunque traduzcas solo unas líneas de cada uno: si falta alguno, la comprobación **Locales** dice cuál. Lo que no traduzcas *dentro* de un archivo puede quedar fuera.

Dentro de un archivo, cada línea es así:

```json
"save": "Save",
```

La izquierda (`"save"`) es la **clave**, el nombre que la app le da a ese texto. La derecha (`"Save"`) es el **valor**, el texto que lee la gente. **Traduces los valores y solo los valores.**

```json
"save": "Guardar",
```

### Reglas

1. **Deja las claves tal cual.** Si una clave cambia, la app deja de encontrar el texto.
2. **Conserva las comillas, comas y llaves.** Cada línea acaba en coma, salvo la última de su grupo. No agregues ni quites ninguna.
3. **Conserva cada `{{nombre}}`.** Son huecos que la app rellena con un navegador, un número o una dirección. Traduce las palabras de alrededor y coloca el hueco donde suene natural en tu idioma:

   ```json
   "opening": "Opening {{browser}}"
   ```

   queda, por ejemplo, `"opening": "Abriendo {{browser}}"`. No traduzcas lo que va entre llaves ni lo borres.
4. **`meta.json` necesita un `name`**, el nombre de tu idioma escrito en tu idioma: `Español`, `Deutsch`, `Português (Brasil)`.
5. **Plurales.** Algunos textos tienen dos formas, que acaban en `_one` y `_other`:

   ```json
   "profiles_one": "{{count}} profile",
   "profiles_other": "{{count}} profiles",
   ```

   La app elige la forma según el número. Escribe en `_one` el texto para exactamente uno y en `_other` el de cualquier otro número. Algunos idiomas necesitan más formas (`_few`, `_many`, `_zero`, `_two`); si el tuyo las necesita, agrégalas junto a estas con el mismo patrón. Están [listadas por idioma aquí](https://www.unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html).
6. **Las claves son opcionales.** Borra la línea entera o déjala en inglés: lo que no traduzcas sale en el idioma base (`es-CL` cae en `es`) y, si no, en inglés. Una traducción a medias ya funciona y la puedes terminar tú u otra persona después.
7. **Sé breve.** El texto cabe dentro de botones y ventanas pequeñas. Si tu traducción es mucho más larga que el inglés, prefiere una redacción más corta.
8. **Usa un registro neutro**, como hablaría un programa a cualquiera, sin jerga ni palabras regionales.

Las notas de versión dentro de la app (`app/src/news.json`) siguen en inglés y español; un idioma nuevo no tiene que traducirlas.

### Una variante regional

Para adaptar un idioma a un país (`es-CL` sobre `es`, `pt-PT` sobre `pt`), crea una carpeta con el código completo y traduce **solo lo que cambia**:

- `meta.json` sigue necesitando su propio `name`: `"name": "Español (Chile)"`.
- Cualquier otro archivo puede contener solo `{}` (dos llaves y nada más): hereda todo del idioma base. Agrega unas líneas a un archivo para cambiar solo esos textos.

El idioma base (`es`) debe existir en `locales`; lo que la variante no diga viene de él.

---

## Empieza por un issue

Todo pull request parte de un issue abierto, y una comprobación busca el enlace. [Abre uno](https://github.com/rgment-dev/LinkUnbound/issues/new/choose): **New translation** para un idioma nuevo o **Translation fix** para corregir un texto. Lleva un minuto, avisa a los demás en qué trabajas y no hace falta que esperes respuesta. Guarda su número para el pull request.

## Envíalo desde la web de GitHub

No necesitas nada en tu computadora: un navegador y tu cuenta de GitHub.

### Un idioma nuevo

1. Abre la carpeta [`locales/en`](https://github.com/rgment-dev/LinkUnbound/tree/main/locales/en). Copiarás sus archivos uno a uno: primero `meta.json`, luego los de `app` y `shell`.
2. Abre el primer archivo y copia todo su texto con el botón de copiar sobre el archivo (los dos cuadrados superpuestos).
3. Vuelve a [`locales`](https://github.com/rgment-dev/LinkUnbound/tree/main/locales) y elige **Add file → Create new file**.
4. En el cuadro del nombre escribe `locales/`, tu código y la ruta del archivo, por ejemplo `locales/de/meta.json`. Cada `/` que escribes crea una carpeta, así que `locales/de/app/settings.json` crea `de` y `app` solo.
5. Pega el texto y traduce los valores (en `meta.json`, pon el `name`).
6. Haz clic en **Commit changes…**. Con el **primer** archivo, elige **Create a new branch for this commit and start a pull request**, ponle a la rama el nombre `feat/german` y haz clic en **Propose changes**. En la página siguiente ponle al pull request un título como `feat(i18n): add German`, escribe `Refs #123` en la descripción, con el número de tu issue, y haz clic en **Create pull request**.
7. Con el resto de archivos, repite los pasos 2 a 5 **en la misma rama**: abre el selector de ramas arriba a la izquierda, elige la tuya (vive en tu fork) y, al hacer clic en **Commit changes…**, deja marcado **Commit directly to the `feat/german` branch**. Cada archivo que agregues aparece solo en tu pull request.

GitHub te pedirá hacer un fork del proyecto la primera vez; acepta, así contribuye quien no es del proyecto. Los nombres que GitHub le da a cada commit (`Create meta.json`) pueden quedar como están: solo el título del pull request llega al historial del proyecto. Un pull request al que aún le faltan archivos está bien: la comprobación **Locales** dice cuáles, y puedes terminar cuando quieras.

Si ya tienes los archivos en tu computadora, hay un atajo: en tu rama elige **Add file → Upload files** y arrastra la carpeta entera.

### Una corrección

1. Abre el archivo que quieres corregir en la carpeta de tu idioma, por ejemplo `locales/de/shell/picker.json`.
2. Haz clic en el lápiz (**Edit this file**) arriba a la derecha.
3. Cambia los valores que suenan mal, y nada más.
4. Haz clic en **Commit changes…**, escribe un título corto como `fix(i18n): correct the German wording of the update notice`, elige **Create a new branch for this commit and start a pull request**, ponle a la rama el nombre `fix/german-wording` y haz clic en **Propose changes**.
5. Escribe `Refs #123` en la descripción, con el número de tu issue, y haz clic en **Create pull request**.

Si no estás seguro de que un texto esté mal, o prefieres no enviarlo tú, con el issue basta.

### La primera vez que contribuyes

Cada persona que contribuye firma un acuerdo único ([CLA](https://github.com/rgment-dev/LinkUnbound/blob/main/CLA.md)). Un bot comenta en tu pull request con la frase que debes responder; lleva un minuto, y tu traducción sigue siendo tuya (conservas los derechos de autor).

---

## Qué dicen las comprobaciones

Las comprobaciones de un pull request esperan a que alguien del proyecto las inicie, al abrirlo y después de cada cambio que subas, así que hasta entonces aparecen en espera. La comprobación **Locales** lee cada carpeta de `locales`. Si algo falla, marca el archivo y la línea en la pestaña **Files changed** de tu pull request, y la pestaña **Checks** lista todos los mensajes. Se arregla haciendo clic en el lápiz sobre el archivo en tu pull request: la comprobación vuelve a correr cuando alguien del proyecto la inicia. Cada mensaje nombra el archivo, la clave y la línea, y dice qué hacer. Los mensajes están en inglés; esta tabla los explica.

| Dice | Qué significa | Qué hacer |
| :-- | :-- | :-- |
| `The file is not valid JSON.` con una pista | Falta o sobra una comilla, coma, llave o barra invertida, y el archivo no se puede leer. La pista dice cuál: una coma al final de la línea, una coma tras el último elemento de una sección, un texto que empieza pero no cierra su comilla ("), unas comillas curvas, comillas simples, una nota (// o /* */). | Ve a la línea que nombra y arregla esa sola cosa. Los textos van entre comillas dobles simples `"`, y toda línea menos la última de su sección acaba en coma. |
| `The file “…” is missing.` | A tu carpeta le falta uno de los archivos que tiene `en`. | Créalo con ese nombre y ruta, aunque solo contenga `{}`. |
| `The folder name “…” is not a language code.` | La carpeta tiene mal el nombre. Puede agregar `Did you mean “…”?`. | Renómbrala como `es`, `fr` o `pt-BR`: idioma en minúsculas, región en mayúsculas tras un guion. |
| `“meta.json” needs a “name” …` o `“name” must be a text …` | El idioma no tiene nombre para el selector. | Rellena `name` en `meta.json` con el nombre de tu idioma, escrito en ese idioma. |
| `“…” does not exist in en (probably a typo in the key).` | Cambiaste una clave, o dejaste una que ya no existe. Puede agregar `Did you mean “…”?`. | Vuelve a poner la clave como en el archivo en inglés, o borra la línea. En una traducción no se agregan ni se renombran claves. |
| `“…” is missing {{name}}. The English text has …` | Un texto perdió, renombró o tradujo uno de sus huecos. | Copia el `{{nombre}}` del texto en inglés a tu traducción, escrito exactamente igual. |
| `“…” has {{name}}, which English does not use` | Un texto tiene un hueco que el inglés no tiene, a menudo una errata. | Bórralo, o corrige la grafía para que coincida con la del inglés. |
| `has a lone { or }` o `a variable is one word like {{appName}}` | Sobró una llave, o un hueco se escribió con un espacio o con `{}` vacío. | Escribe los huecos con dos llaves y el nombre, como en el inglés. |
| `The key “…” appears twice in the same section.` | Se pegó una línea dos veces. | Deja solo una. |
| `is a section in en` / `is a text in en` | Un texto se volvió sección o al revés, normalmente tras borrar una llave. | Déjalo igual que el archivo en inglés. |
| `holds a number` (o una lista, o true o false) | Un valor no es un texto entre comillas. | Ponlo entre comillas. |

Dos cosas **no** son errores:

- **Textos que faltan.** La comprobación cuenta cuánto está traducido (`40% translated`) y lista como aviso lo que aún sale en el idioma base o en inglés. Una traducción con huecos se acepta. Solo es error que falte un **archivo**.
- **Notas** como `is a plural form (“few”) that “de” does not use, so it is ignored`: escribiste una forma de plural que tu idioma no necesita. No hace daño; déjala o bórrala.

No necesitas nada para comprobar tu trabajo: lo hace el pull request. Si quieres, con Node instalado y el proyecto descargado puedes correr la misma comprobación en tu computadora:

```sh
npm run locales
```

Si un mensaje no se entiende, deja un comentario en tu pull request y alguien del proyecto te ayudará.

---

## Reglas del pull request

- **Un idioma por pull request**, y solo archivos de `locales`.
- **`Refs #123`** en la descripción, con el número de tu issue.
- Deja el título en inglés, con la forma `feat(i18n): add German` o `fix(i18n): correct the German wording of the update notice`: pasa a ser la línea del historial del proyecto.
- El resto de la descripción puede ser corto, en inglés o en el idioma que traduces. Di qué tradujiste y, en una corrección, qué sonaba mal.
- **No pongas configuración ni notas de ninguna herramienta** en el pull request, solo la traducción.
- Tu traducción se publica bajo la licencia del proyecto; mira [License and CLA](https://github.com/rgment-dev/LinkUnbound/blob/main/CONTRIBUTING.md#license-and-cla).

Gracias. Una traducción es lo más útil que puede dar a TaBear una persona que no programa.
