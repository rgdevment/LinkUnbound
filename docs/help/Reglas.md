# Reglas

Una regla le dice a TaBear *«los enlaces como este se abren siempre ahí»*, para que deje de preguntar. Las creas desde el [[selector|El-selector]] mientras trabajas, o desde **Ajustes › Reglas** antes de necesitarlas.

![La página Reglas: las reglas en grupos, en el orden en que ganan, con el campo para buscarlas o probar un enlace arriba](https://raw.githubusercontent.com/rgment-dev/LinkUnbound/main/resources/assets/store/screenshots/es/03-reglas.png)

## Los alcances

| Alcance | Se escribe | Coincide con |
| :-- | :-- | :-- |
| **Esta URL** | `https://docs.google.com/document/d/abc` | Esa dirección exacta |
| **Empieza con**, **Termina con**, **Contiene** | `https://github.com/mi-equipo`, `.pdf`, `mi-equipo` | Las direcciones con ese trozo al inicio, al final o en cualquier parte |
| **Subdominio** (host) | `docs.google.com` | Todos los enlaces de ese host, y nada más |
| **Sitio** | `google.com` | El sitio y todos sus subdominios: `mail.google.com`, `drive.google.com`… |
| **Desde** (una aplicación) | `Slack` | Todo lo que envía esa aplicación, sea cual sea la dirección |
| **Tipo de archivo** | `pdf` | Los archivos de ese tipo que abres desde tu equipo |

Cada regla indica un **navegador** (y perfil) y puede pedir una **ventana privada**, si ese navegador la tiene.

## Qué regla gana

Cuando varias reglas coinciden con un enlace:

1. **Una regla atada a una aplicación gana sobre cualquier regla de dirección.** Nombrar el origen es una decisión deliberada: *«todo lo de Teams va a Edge»* no debería quedar anulado por una regla general para `github.com`.
2. Entre las demás, **gana la más precisa**: primero una URL exacta, luego una parte de la dirección, después un subdominio y al final el sitio entero.

**Ajustes › Reglas** las muestra en ese mismo orden: si coinciden varias, gana la que está más arriba.

### Ejemplo

| Regla | Abre en |
| :-- | :-- |
| Sitio `google.com` | Firefox |
| Subdominio `docs.google.com` | Chrome · Trabajo |
| Desde `Slack` | Brave |

- `https://mail.google.com/…` desde tu correo → **Firefox** (solo coincide la regla del sitio).
- `https://docs.google.com/…` desde tu correo → **Chrome · Trabajo** (el subdominio es más preciso que el sitio).
- `https://docs.google.com/…` con clic en Slack → **Brave** (la regla de la aplicación gana a todas las de dirección).

## Cuando una regla decide

El enlace se abre directamente y aparece un aviso breve en una esquina de la pantalla: *Abierto en Firefox · Una regla decidió por google.com*, con un botón **Deshacer** durante seis segundos. El aviso nunca te quita el teclado, así que puedes seguir escribiendo.

**Deshacer** borra la regla que acaba de decidir. Ese enlace ya está abierto, pero desde el siguiente, los enlaces que cubría vuelven a preguntarte. Es la salida rápida de una regla que creaste por error.

Si prefieres no ver el aviso, desactiva **Ajustes › Aplicación › Avisar cuando una regla abre sin preguntar**.

Si el navegador de la regla ya no está o no arranca, el aviso dice *La regla no pudo abrir …* y ofrece *Elige un navegador esta vez*.

## Administrar las reglas en Ajustes

**Ajustes › Reglas** muestra todas las reglas y cuántas son, en grupos que van en el orden en que ganan: *Desde una aplicación*, *Una dirección exacta*, *Parte de la dirección*, *Subdominio*, *Todo el sitio* y *Tipo de archivo*. Las que perdieron su navegador o su perfil, y las privadas cuyo navegador no abre ventanas privadas, van primero, en *Necesitan un navegador*: cada una dice por qué, y con **Elegir otro navegador** vuelve a funcionar.

- **Busca o prueba un enlace** en el campo de arriba. Escribe para filtrar la lista por sitio, aplicación o navegador. Pega un enlace y TaBear te dice dónde se abriría y qué regla decide; si tienes reglas de aplicaciones, también puedes elegir desde cuál llega.
- **Cambia el navegador** de una regla desde su menú, sin tocar su alcance.
- **Edita** una regla con el lápiz.
- **Elimina** una regla con su botón. No pregunta antes: un aviso ofrece **Deshacer** durante diez segundos (o `Ctrl+Z`, `⌘Z` en Mac). Los enlaces que cubría vuelven a preguntarte.
- **Agregar regla** abre un pequeño formulario:
  - **Cuándo**: *Todo el sitio*, *Este subdominio*, *La URL empieza con*, *La URL termina con*, *La URL contiene*, *Esta URL exacta*, *Los enlaces de una aplicación* o *Un tipo de archivo*.
  - El valor: un sitio, un subdominio, un trozo de la dirección, una dirección entera, un tipo de archivo, o la aplicación, que puedes buscar o escribir tal como la muestra el selector (*Slack*, de «Desde Slack»).
  - **Abrir en**: el navegador y el perfil.
  - **En ventana privada**, si la quieres.

El formulario revisa lo que escribes y te dice qué está mal en palabras simples:

| Mensaje | Qué significa |
| :-- | :-- |
| *Eso no es una dirección completa; empieza por https://* | *Esta URL exacta* necesita la dirección entera |
| *Eso no es un dominio; prueba con algo como docs.google.com* | Lo que escribiste no puede ser un host |
| *Un nombre suelto no es un sitio* | `intranet` no es un sitio; elige *Subdominio* o escribe un dominio completo |
| *Esa terminación la comparten muchos sitios; escribe uno concreto, como bbc.co.uk* | Una regla de sitio para `co.uk` o `github.io` cubriría miles de sitios sin relación, así que se rechaza |
| *Ese navegador no abre ventanas privadas* | Desmarca *En ventana privada* o elige otro navegador |
| *Ya hay una regla para eso* | Cambia la que ya existe en la lista |

## Bueno saber

- Guardar una regla para algo que ya tiene una la **reemplaza**; nunca quedan dos reglas peleando.
- Una regla de aplicación solo se ofrece cuando se conoce la aplicación. Un enlace abierto desde un archivo en el escritorio informa el shell del sistema (`explorer` en Windows); si vale la pena una regla para eso, lo decides tú.
- En Mac, una regla de aplicación se guarda con el identificador de paquete de la app (`com.tinyspeck.slackmacgap`), así que sigue funcionando si cambias el idioma del sistema.
- Las reglas viven en `rules.json`, en tu carpeta de datos. Consulta [[Privacidad]].
- **Ajustes › Mantenimiento › Restablecer la configuración** borra todas las reglas de una vez.
