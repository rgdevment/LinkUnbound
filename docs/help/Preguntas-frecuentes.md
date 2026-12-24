# Preguntas frecuentes

**¿Qué es TaBear, en una frase?**
Una aplicación pequeña que se convierte en tu navegador predeterminado y luego te deja elegir, para cada enlace, qué navegador y perfil real lo abre, o recuerda la elección por ti.

**¿Para quién es?**
Para cualquiera con más de un navegador o perfil: trabajo y personal, la cuenta de un cliente, un navegador para desarrollar y otro para todo lo demás. Si alguna vez un enlace de Teams se te abrió en el perfil equivocado, es para ti.

**¿Es gratis?**
Sí. Libre y de código abierto bajo la GPL-3.0. Sin versión premium, sin suscripción, sin nada guardado bajo llave, y eso incluye usarlo en toda una empresa. Solo redistribuirlo dentro de un producto propio necesita [otros términos](https://github.com/rgment-dev/LinkUnbound/blob/main/COMMERCIAL.md).

**¿Rastrea lo que navego?**
No. Los enlaces se reparten en memoria y nunca se registran. Una dirección solo llega al disco dentro de una regla que pediste recordar para esa dirección exacta. Consulta [[Privacidad]].

**¿Necesita internet?**
No. Funciona completamente sin conexión. La única petición que hace por su cuenta es revisar si hay una versión nueva, y puedes desactivarla. Consulta [[Actualizaciones]].

**¿Es un navegador? ¿Perderé mis extensiones o marcadores?**
No es un navegador; solo recibe los enlaces y los entrega. Tus navegadores quedan exactamente como están.

**¿Hace más lento abrir enlaces?**
No se nota. La parte que recibe los enlaces es pequeña, está escrita en Rust y ya está funcionando en la bandeja. Con **Iniciar con el sistema** activado, hasta el primer enlace del día se abre al instante.

**¿Qué navegadores admite?**
Cualquiera que el sistema conozca: Chrome, Edge, Firefox, Brave, Vivaldi, Opera, Arc, Safari, LibreWolf, Zen y el resto. También puedes agregar cualquier programa a mano, con sus propios argumentos. Consulta [[Navegadores y perfiles|Navegadores-y-perfiles]].

**¿Maneja perfiles?**
Sí. Se detectan los perfiles de los navegadores basados en Chromium y de Firefox y sus parientes, con su nombre y su color, en Windows, Mac y Linux. Puedes mostrarlos cada uno por separado o agrupados bajo su navegador. Safari y Arc aparecen como un solo destino cada uno. Consulta [[Navegadores y perfiles|Navegadores-y-perfiles]].

**¿Una regla puede depender de la aplicación donde hice clic?**
Sí: *«todo lo de Slack en Brave»*. Ese tipo de regla gana sobre cualquier regla de dirección. Consulta [[Reglas]].

**¿Funciona con los SafeLinks de Microsoft?**
Sí. Los desenvuelve antes de revisar las reglas, así que las reglas ven el destino real, y el selector también lo muestra.

**¿Por qué Teams y Outlook siguen abriendo Edge?**
Normalmente por un ajuste de esas aplicaciones; a veces por un canal hacia Edge que Windows 11 no deja interceptar a nadie. Consulta [[Solución de problemas|Solución-de-problemas#teams-u-outlook-abren-edge]].

**¿Puede abrir archivos locales?**
Documentos web, sí, si eliges TaBear para ellos: `.html`, `.pdf` y otros en Windows; `.html` y `.xhtml` en Mac y en Linux.

**¿Tiene atajos de teclado?**
En el selector: `1`–`9` y luego letras para elegir, las flechas y `Enter` para abrir el que está marcado, `Tab` para cambiar qué se recuerda, `Shift` para privado, `Ctrl+P` para fijar el modo privado, `Ctrl+C` para copiar, `Esc` para cerrar (`⌘` en vez de `Ctrl` en Mac). En cualquier lugar: `Alt+Shift+L` abre los ajustes (en Linux con Wayland, tu escritorio te pide confirmarlo primero). Los ajustes también se usan solo con el teclado: consulta [[Ajustes|Ajustes#usar-tabear-con-el-teclado]] y [[El selector|El-selector#abrir-el-enlace]].

**¿Puedo sincronizar las reglas entre equipos?**
No viene incluido, a propósito: no hay nube. Las reglas son un archivo de texto (`rules.json`); puedes copiarlo a otro equipo con TaBear cerrado. En otro sistema, las reglas de aplicación pueden no coincidir, porque las aplicaciones se nombran distinto en Windows, macOS y Linux.

**¿Funciona en Linux?**
Sí, en beta: con GNOME o KDE Plasma, en Wayland o X11, desde un paquete `.deb` o `.rpm`. Por ahora solo se ha probado en máquinas virtuales (Ubuntu 24.04 y 26.04, Debian 13 y Fedora con KDE Plasma), así que en hardware real algo todavía puede sorprenderte; si pasa, [cuéntanos](https://github.com/rgment-dev/LinkUnbound/issues/new?template=bug_report.yml). En Wayland tu escritorio decide dónde se abre el selector, porque Wayland no les deja a las apps ubicar sus ventanas. Consulta [[Instalación|Instalación#linux-beta]].

**¿En qué idiomas está?**
Inglés y español, elegido automáticamente según tu sistema o en **Ajustes › Aplicación**. ¿Quieres agregar el tuyo? Consulta [[Cómo ayudar|Cómo-ayudar]].

**¿Dónde se guardan mis datos?**
En `%USERPROFILE%\.tabear\` en Windows, en `~/Library/Application Support/LinkUnbound/` en Mac y en `~/.local/share/LinkUnbound/` en Linux. Consulta [[Privacidad]].

**¿Por qué el instalador de GitHub muestra una advertencia en Windows?**
Está firmado con un certificado autofirmado, porque los de confianza cuestan cientos de dólares al año. Instálalo desde Microsoft Store para evitarla. Consulta [[Instalación]].

**¿En qué se diferencia de otros selectores de navegador?**
Una sola aplicación para Windows, macOS *y* Linux, reglas según la aplicación de donde vino el enlace (no solo la dirección), perfiles detectados por sí solos y actualizaciones automáticas firmadas, todo sin escribir un archivo de configuración. El [README](https://github.com/rgment-dev/LinkUnbound#alternatives) enumera las alternativas con honestidad, por si otra te queda mejor.

**¿Quién lo hace?**
Un desarrollador independiente, [@rgment-dev](https://github.com/rgment-dev), que también hace [Tisty](https://www.tisty.app/) y [CoPanda](https://www.copanda.app/). Sin empresa, sin inversionistas.

**¿Cómo puedo apoyarlo?**
Dale una estrella al repositorio, cuéntale a alguien, o [patrocínalo](https://github.com/sponsors/rgment-dev) / [invítale un café](https://buymeacoffee.com/rgdevment). Consulta [[Cómo ayudar|Cómo-ayudar]].
