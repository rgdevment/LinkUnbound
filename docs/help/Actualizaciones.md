# Actualizaciones

Cómo se actualiza tabear depende de dónde lo instalaste.

| Instalado desde | Cómo se actualiza |
| :-- | :-- |
| **Microsoft Store** | Por la Store, como cualquier otra aplicación de la Store. tabear nunca lee el canal de versiones |
| **Instalador de GitHub** (`.exe`) | Solo, con un clic |
| **winget** | Solo, con un clic, como una copia descargada. `winget upgrade --all` lo omite; `winget upgrade rgdevment.LinkUnbound` funciona |
| **Homebrew** | Solo, con un clic, como una copia descargada. `brew upgrade` también funciona (y migra el cask anterior `linkunbound` a `tabear` automáticamente) |
| **Imagen de disco** (`.dmg`) | Solo, con un clic, una vez que está en Aplicaciones |
| **Paquete de Linux** (`.deb`, `.rpm`) | Solo, con un clic. El sistema te pide tu contraseña para instalar el paquete nuevo |

## Cómo se entera

tabear lee un archivo pequeño que el proyecto publica en GitHub con el número de la última versión. Es **la única petición de red que hace por su cuenta**:

- **20 segundos** después de iniciar, luego cada **seis horas**, y cada vez que abres la ventana de ajustes. Esas revisiones solo llegan a la red una vez cada 24 horas; entretanto reutilizan la última respuesta. **Buscar ahora** pregunta en el momento.
- **Solo lectura**: descarga el número de versión; no se envía nada sobre ti, tus enlaces ni tus reglas.
- Si no hay conexión, simplemente lo intenta más tarde. tabear funciona completamente sin conexión.

Para revisar solo cuando tú lo pidas, desactiva **Ajustes › Aplicación › Buscar versiones nuevas en segundo plano**. Así solo busca mientras la ventana de ajustes está abierta, o cuando presionas **Buscar ahora** en **Acerca de**.

## Instalar una actualización

Cuando hay una versión nueva:

- aparece una franja arriba del selector: *Versión 2.x lista*, con **Actualizar** y **Ahora no**;
- **Ajustes › Acerca de** dice *Versión 2.x disponible*, con **Actualizar**.

Al presionar **Actualizar** se descarga el instalador, se verifica y se ejecuta. tabear se reinicia solo un momento después. **No se descarga ni se instala nada hasta que lo presionas.**

Antes de ejecutar un solo byte del instalador, tabear verifica su **firma** con una clave incluida en la copia que estás usando, y comprueba que viene de la versión que se te ofreció. Un archivo alterado o fuera de lugar se rechaza (*La dirección de descarga no es la de nuestras versiones*).

En Mac, el instalador que se descarga es el de tu chip (Apple Silicon o Intel).

En Linux, tabear descarga el paquete del mismo tipo que instalaste (`.deb` o `.rpm`) para tu máquina, y el sistema te pide tu contraseña antes de instalarlo, como con cualquier paquete. Si dices que no, nada cambia, y puedes presionar **Actualizar** de nuevo más tarde.

## Versiones candidatas

**Ajustes › Acerca de › Recibir versiones candidatas** ofrece versiones antes de que sean estables. Llegan antes y están menos probadas. Desactívalo para volver a las estables cuando quieras.

En Mac con Homebrew, el cask `tabear-beta` también sigue las versiones preliminares.

## Cuando una actualización no se puede instalar

| Mensaje | Qué hacer |
| :-- | :-- |
| *Instálala desde Microsoft Store: esta copia no puede hacerlo por sí sola* | Abre la Store › Biblioteca › Obtener actualizaciones |
| *Mueve tabear a Aplicaciones y ábrelo desde ahí; desde la imagen de disco no puede actualizarse* | Arrástralo primero a Aplicaciones |
| *Esta copia no puede reemplazarse a sí misma* | Descarga la versión nueva desde [Releases](https://github.com/rgdevment/LinkUnbound/releases/latest) e instálala a mano |
| *Esa versión ya no se ofrece; ahora se ofrece la 2.x* | Salió una versión más nueva entretanto; presiona Actualizar otra vez |
| *No se pudo actualizar* | Reintenta; si sigue fallando, instala a mano e [infórmalo](https://github.com/rgdevment/LinkUnbound/issues/new) |

La versión de la Store llega cuando la certificación de Microsoft la deja pasar, lo que puede ser unos días después de la versión de GitHub.
