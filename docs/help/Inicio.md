<p align="center">
  <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/app/src-tauri/icons/128x128.png" width="110" height="110" alt="tabear"/>
</p>

<h1 align="center">El wiki de tabear</h1>

<p align="center"><strong>Elige tú en qué navegador se abre cada enlace.</strong><br/>Sin cuentas. Sin suscripciones. Sin telemetría. Sin nube.</p>

<p align="center"><a href="Home">English</a> · <strong>Español</strong></p>

---

Haces clic en un enlace en Teams, en Slack, en un correo o en un PDF, y se abre en el navegador que decidió el sistema, en el perfil que quedó abierto la última vez. Lo del trabajo termina en tu navegador personal, lo personal en el del trabajo, y cambiar el navegador predeterminado cada semana no es una solución.

tabear se convierte en el navegador predeterminado y luego **te pregunta a ti**. Si ya tienes una regla para ese enlace, se abre al instante el navegador correcto. Si no, aparece un pequeño selector junto al puntero (en Wayland, donde lo ubique tu escritorio) y eliges con un clic o una tecla, en ventana normal o privada, en el perfil que quieras.

Funciona en **Windows**, **macOS** y **Linux**, es gratuito y de código abierto, y los enlaces que abres nunca salen de tu equipo.

![Un enlace en un chat abre el selector, con Chrome, Edge y Firefox y sus perfiles, Brave y Zen, y se elige el perfil del trabajo](https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/picker-hero-es.webp)

## En 30 segundos

1. [[Instálalo|Instalación]] desde Microsoft Store, con winget, con Homebrew o desde un paquete `.deb` o `.rpm`.
2. Hazlo navegador predeterminado: la ventana de ajustes te guía ([[Primeros pasos|Primeros-pasos]]).
3. Haz clic en cualquier enlace. Aparece el selector; presiona la tecla de un navegador o haz clic en él.
4. ¿Quieres que no vuelva a preguntar por ese sitio? Elige un alcance (*Todo el sitio*, *Desde Slack*…) antes de elegir el navegador. Eso es una regla.

## Para empezar

- [[Instalación]]: Microsoft Store, winget, Homebrew, descarga directa o un paquete de Linux.
- [[Primeros pasos|Primeros-pasos]]: hacerlo navegador predeterminado y dónde vive la aplicación.
- [[Cómo funciona|Cómo-funciona]]: qué pasa entre tu clic y el navegador que se abre.

## Usarlo a diario

| | |
| :-- | :-- |
| [El selector](El-selector) | Elegir navegador, ventanas privadas, los seis estilos, los perfiles agrupados y todas las teclas |
| [Reglas](Reglas) | Los cuatro alcances, qué regla gana y el aviso con *Deshacer* |
| [Navegadores y perfiles](Navegadores-y-perfiles) | Qué detecta, los perfiles de Chromium y agregar un navegador a mano |
| [Ajustes](Ajustes) | Las seis páginas de la ventana de ajustes |
| [Enlaces desde otras apps](Enlaces-desde-otras-apps) | La dirección `linkunbound://`, para desarrolladores y usuarios avanzados |

## Tus datos y tu copia

- [[Privacidad]]: qué se guarda, dónde, y la única petición de red que hace la aplicación.
- [[Actualizaciones]]: cómo se actualiza sola, las versiones candidatas, la Store y Homebrew.
- [[Si vienes de la 1.x|Si-vienes-de-la-1.x]]: qué lee la 2.0 de la versión anterior y qué deja de lado.

## Cuando algo sale mal

- [[Solución de problemas|Solución-de-problemas]]: enlaces que no llegan, Teams y Outlook que abren Edge, un navegador que no aparece y cómo armar un informe.
- [[Preguntas frecuentes|Preguntas-frecuentes]]
- [[Cómo ayudar|Cómo-ayudar]]: informar errores, proponer ideas, traducir o programar.

## Por qué existe

Detrás de tabear no hay una empresa. Es un desarrollador que se cansó de que el sistema operativo decidiera en qué navegador se abre un enlace, hizo una herramienta para resolverlo y la compartió con quien tenga la misma molestia. Por eso no hay anuncios, ni telemetría, ni cuentas, ni versión premium: lo que instalas es la aplicación completa, y lo único que le pregunta a la red es si existe una versión nueva.

---

tabear es libre y de código abierto bajo la GPL-3.0. El código, los reportes y las versiones están en el [repositorio principal](https://github.com/rgdevment/LinkUnbound), y la página del proyecto es [tabear.app](https://www.tabear.app/).
