# Actualizaciones

Cómo se actualiza TaBear depende de dónde lo instalaste.

| Instalado desde | Cómo se actualiza |
| :-- | :-- |
| **Microsoft Store** | Por la Store, como cualquier otra aplicación de la Store. TaBear solo lee el canal de versiones cuando no puede leer el catálogo de la Store |
| **Instalador de GitHub** (`.exe`) | Solo, con un clic |
| **winget** | Solo, con un clic, como una copia descargada. `winget upgrade --all` lo omite; `winget upgrade rgdevment.LinkUnbound` funciona |
| **Homebrew** | Solo, con un clic, como una copia descargada. `brew upgrade` también funciona (y migra el cask anterior `linkunbound` a `tabear` automáticamente) |
| **Imagen de disco** (`.dmg`) | Solo, con un clic, una vez que está en Aplicaciones |
| **Paquete de Linux** (`.deb`, `.rpm`) | Solo, con un clic. El sistema te pide tu contraseña para instalar el paquete nuevo. Nunca sin preguntar |

## Cómo se entera

TaBear lee un archivo pequeño y firmado que el proyecto publica con el número de la última versión. Es **la única petición de red que hace por su cuenta**:

- **20 segundos** después de iniciar, luego cada **seis horas**, y cada vez que abres la ventana de ajustes. Esas revisiones solo llegan a la red una vez cada 24 horas; entretanto reutilizan la última respuesta. **Buscar ahora** pregunta en el momento.
- **Solo lectura**: descarga el número de versión; no se envía nada sobre ti, tus enlaces ni tus reglas.
- Si no hay conexión, simplemente lo intenta más tarde. TaBear funciona completamente sin conexión.

Para revisar solo cuando tú lo pidas, desactiva **Ajustes › Aplicación › Buscar versiones nuevas en segundo plano**. Así solo busca mientras la ventana de ajustes está abierta, o cuando presionas **Buscar ahora** en **Acerca de**.

### De dónde lo lee

Pide el archivo a estas direcciones, en orden, hasta que una responde con un canal que verifica:

1. tu fuente propia, si pusiste una (más abajo);
2. `www.tabear.app/update/`, en Cloudflare, que redirige a GitHub;
3. `rgment.dev/update/tabear/`, también en Cloudflare, que redirige a GitHub;
4. `raw.githubusercontent.com/rgdevment/LinkUnbound/manifest/`, en GitHub;
5. las direcciones que anunció antes un canal firmado.

Cada una ve tu dirección IP y la versión de TaBear, nada más. Si una no responde, se pregunta a la siguiente; si no responde ninguna, TaBear lo intenta más tarde.

Cada archivo va **firmado** (SLH-DSA, con minisign) con la clave del proyecto, se verifica con una clave incluida en tu copia y lleva una fecha que nunca retrocede. Un archivo que no verifica, o que es más viejo que el más nuevo que tu copia ya aceptó, se salta: nadie en el camino puede ofrecerte una versión vieja como si fuera nueva. Si el canal más nuevo que aceptó tiene más de 30 días, TaBear pregunta a todas las direcciones y se queda con el más nuevo; **Buscar ahora** lo hace siempre.

### Tu fuente propia

**Ajustes › Aplicación › Fuente propia de actualizaciones** acepta una dirección `https` que sirva los mismos archivos firmados, por ejemplo un espejo. Se consulta antes que las nuestras y se verifica igual, así que una dirección equivocada solo puede fallar. Déjala vacía para usar solo las nuestras.

## Instalar una actualización

Cuando hay una versión nueva:

- aparece una franja arriba del selector: *Versión 2.x lista*, con **Actualizar** y **Ahora no**;
- **Ajustes › Acerca de** dice *Versión 2.x disponible*, con **Actualizar**.

Al presionar **Actualizar** se descarga el instalador, se verifica y se ejecuta. TaBear se reinicia solo un momento después. **No se descarga ni se instala nada hasta que lo presionas**, salvo que hayas activado **Ajustes › Aplicación › Instalar las actualizaciones solas** (Windows y macOS): entonces la descarga sigue a la revisión, y se instala cuando el selector no está a la vista.

Antes de ejecutar un solo byte del instalador, TaBear verifica su **firma** con una clave incluida en la copia que estás usando, y comprueba que viene de la versión que se te ofreció. Un archivo alterado o fuera de lugar se rechaza (*La dirección de descarga no es la de nuestras versiones*).

En Mac, el instalador que se descarga es el de tu chip (Apple Silicon o Intel).

En Linux, TaBear descarga el paquete del mismo tipo que instalaste (`.deb` o `.rpm`) para tu máquina y verifica su firma de la misma forma; luego el sistema te pide tu contraseña para instalarlo, y TaBear se reinicia solo. Si dices que no, no se instala nada y tu copia queda como estaba. En Linux no hay instalación sin preguntar: TaBear te avisa cuando hay una versión nueva, y la actualización espera tu clic y tu contraseña. Después de actualizar, TaBear vuelve en la versión nueva sin cerrar sesión; en otra sesión gráfica de la misma cuenta, al siguiente inicio de sesión.

## Versiones candidatas

**Ajustes › Acerca de › Recibir versiones candidatas** ofrece versiones antes de que sean estables. Llegan antes y están menos probadas. Desactívalo para volver a las estables cuando quieras.

En Mac con Homebrew, el cask `tabear-beta` también sigue las versiones preliminares.

## Cuando una actualización no se puede instalar

| Mensaje | Qué hacer |
| :-- | :-- |
| *Instálala desde Microsoft Store: esta copia no puede hacerlo por sí sola* | Abre la Store › Biblioteca › Obtener actualizaciones |
| *Mueve TaBear a Aplicaciones y ábrelo desde ahí; desde la imagen de disco no puede actualizarse* | Arrástralo primero a Aplicaciones |
| *Esta copia no puede reemplazarse a sí misma* | Descarga la versión nueva desde [Releases](https://github.com/rgdevment/LinkUnbound/releases/latest) e instálala a mano |
| *Esa versión ya no se ofrece; ahora se ofrece la 2.x* | Salió una versión más nueva entretanto; presiona Actualizar otra vez |
| *Esta copia no se instaló desde el paquete .deb o .rpm, así que no puede actualizarse sola; descarga el paquete desde la web* (Linux) | Instala el `.deb` o el `.rpm` desde [Releases](https://github.com/rgdevment/LinkUnbound/releases/latest) como en [Instalación](Instalación#linux-beta); desde ahí se actualiza sola |
| *La actualización se descargó, pero no se instaló. Si el sistema no te pidió la contraseña, descarga el paquete desde la web y ábrelo con tu instalador de software* (Linux) | Descarga el `.deb` o el `.rpm` desde [Releases](https://github.com/rgdevment/LinkUnbound/releases/latest) y ábrelo con tu instalador de software, o instálalo desde una terminal como en [Instalación](Instalación#linux-beta) |
| *No se pudo actualizar* | Reintenta; si sigue fallando, instala a mano e [infórmalo](https://github.com/rgdevment/LinkUnbound/issues/new) |

La versión de la Store llega cuando la certificación de Microsoft la deja pasar, lo que puede ser unos días después de la versión de GitHub.
