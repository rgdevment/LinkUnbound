# Privacidad

**Todo queda en tu equipo.** tabear no tiene cuenta, ni servidor, ni telemetría, ni analítica, ni anuncios. Los enlaces que abres nunca salen de tu equipo. No es una promesa en la que tengas que confiar: el código es [abierto](https://github.com/rgdevment/LinkUnbound) y puedes vigilar su tráfico de red por tu cuenta.

![Nada sale de tu equipo: sin cuentas, sin suscripciones, sin telemetría](https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/store/screenshots/es/06-privado.png)

Esta página es la versión corta. La política completa es [PRIVACY.md](https://github.com/rgdevment/LinkUnbound/blob/main/PRIVACY.md) en el repositorio (en inglés).

## Qué guarda

| Qué | Dónde se guarda | Para qué |
| :-- | :-- | :-- |
| Tus **reglas** | `rules.json` | Con qué coincide cada regla, su navegador, su aplicación si la tiene y si es privada |
| Tus **navegadores** | `browsers.json` | Nombre, ruta, argumentos, ícono |
| Tus **preferencias** | `preferences.json` | Tema, idioma, atajo, aspecto del selector… |
| **Íconos** | `icons\` | Extraídos de tus navegadores, para mostrarlos en el selector |
| La última **revisión de actualizaciones** | `update.json` | Para no preguntarle a GitHub más de una vez al día |
| Un **registro de errores** | `errors.log` | Solo las últimas 200 líneas, sin datos personales (más abajo) |

## Qué nunca guarda

- **Ningún historial de enlaces.** Una dirección se mantiene en memoria mientras se reparte y luego se olvida. Solo llega al disco dentro de una regla que pediste recordar para *esa dirección exacta*.
- **Nada de la aplicación de donde vino un enlace**, salvo su nombre. Para ofrecer «todo lo de Slack», tabear lee qué aplicación estaba al frente cuando llegó el enlace: su nombre e identificador, nunca sus ventanas, su título ni su contenido. Solo se escribe en el disco cuando guardas una regla para esa aplicación.

> Una regla de **Esta URL** guarda la dirección completa, con su consulta, porque es lo que tiene que coincidir. Si un enlace lleva una sesión o un token para restablecer algo, elige el subdominio o el sitio.

## Dónde están los archivos

| Sistema | Carpeta |
| :-- | :-- |
| Windows | `%LOCALAPPDATA%\LinkUnbound\` |
| macOS | `~/Library/Application Support/LinkUnbound/` |
| Linux | `~/.local/share/LinkUnbound/` (o dentro de `$XDG_DATA_HOME` si lo definiste) |

Pega la ruta en la barra de direcciones del Explorador de archivos, o en el Finder usa **Ir › Ir a la carpeta…** (`⇧⌘G`). Todos los archivos son JSON o texto plano: puedes abrirlos y leerlos.

En Mac, establecer tabear como predeterminado también anota qué navegador tenía ese rol antes (solo su identificador), para que *Dejar de ser el navegador predeterminado* pueda devolverle los enlaces. En Linux ese navegador queda anotado detrás de tabear en el `~/.config/mimeapps.list` de tu sistema, por la misma razón.

## La red

tabear hace una sola petición por su cuenta: leer el número firmado de la última versión. Pregunta primero a tu fuente propia si pusiste una, luego a `www.tabear.app` y `rgment.dev` (en Cloudflare, que redirigen a GitHub), luego a GitHub (`raw.githubusercontent.com`), y se detiene en la primera que responde con un archivo que verifica. Cada una ve tu dirección IP y la versión de tabear, nada más. Es de solo lectura, se rinde a los cinco segundos por petición y falla en silencio. Los detalles, la fuente propia y cómo desactivarla están en [[Actualizaciones]].

La única otra descarga es el instalador de una versión nueva, y solo cuando presionas **Actualizar**. Una copia de Microsoft Store no hace ninguna de las dos: le pregunta a la Store.

## El registro de errores

Cuando algo falla (un navegador no arranca, una regla no se puede guardar), se escribe una línea en `errors.log`: la hora, qué falló y por qué. Antes de escribirla:

- una dirección se recorta a su esquema, host y puerto (`https://mail.google.com/…`);
- tu carpeta de usuario se escribe como `~`, y los demás nombres de usuario en rutas se reemplazan por `…`.

Solo se conservan las últimas 200 líneas. El registro nunca sale de tu equipo salvo que tú lo compartas.

## El informe de diagnóstico

**Ajustes › Acerca de › Guardar informe…** escribe un único archivo Markdown, `tabear-diagnostico.md`, y el mensaje en pantalla dice exactamente dónde quedó. Contiene la versión, tu sistema, el estado del registro, los nombres de tus navegadores, tus preferencias, tus reglas y el registro de errores. **No** contiene las direcciones que abres. No se envía a ninguna parte: tú decides si lo adjuntas a un reporte.

Sí nombra los sitios para los que tienes reglas y las aplicaciones a las que están atadas. Léelo antes de publicarlo.

## Enlaces desde otras apps

Una aplicación que envía un enlace por `linkunbound://` no recibe nada de vuelta: ni qué navegador lo abrió, ni si decidió una regla, ni tus reglas. Solo se aceptan enlaces `http` y `https`. Consulta [[Enlaces desde otras apps|Enlaces-desde-otras-apps]].

## Borrarlo todo

1. **Ajustes › Mantenimiento › Quitar tabear de Windows** (en Mac y en Linux, *Dejar de ser el navegador predeterminado*), para que los enlaces vuelvan a otro navegador.
2. Desinstala: Configuración de Windows › Aplicaciones (`winget uninstall rgdevment.LinkUnbound`), arrastra `tabear.app` a la papelera (`brew uninstall --cask tabear`), o en Linux `sudo apt remove tabear` o `sudo dnf remove tabear`.
3. Borra la carpeta de datos de arriba. En Windows, también `%APPDATA%\LinkUnbound\` si una versión muy antigua la dejó.
4. En Mac, si quieres: `~/Library/Preferences/dev.rgdevment.linkunbound.plist` y el ítem de inicio en Ajustes del Sistema › General › Ítems de inicio.
5. En Linux, si quieres: `~/.config/autostart/dev.rgdevment.linkunbound.desktop`, si habías activado *Iniciar con el sistema*.

Después de eso, no queda nada de tabear en tu sistema.

**Ajustes › Mantenimiento › Restablecer la configuración** es la opción intermedia: borra todas las reglas y navegadores sin desinstalar.
