# Solución de problemas

## Los enlaces siguen abriéndose en mi navegador de antes

TaBear todavía no es el navegador predeterminado, o algo le quitó ese rol.

1. Abre **Ajustes › Predeterminadas**. Si no dice *TaBear recibe todos tus enlaces*, la lista *Qué abre cada tipo hoy* muestra qué app se quedó con cada uno; sigue [[Primeros pasos|Primeros-pasos]].
2. Si dice **TaBear no está recibiendo los enlaces**, el motivo y el botón que lo arregla están ahí mismo (normalmente **Reparar**). Consulta [[Ajustes|Ajustes#cuando-los-enlaces-no-llegan]].
3. Algunos navegadores piden volver a ser predeterminados después de una actualización. Si dijiste que sí, vuelve a elegir TaBear.

## Teams u Outlook abren Edge

Los dos tienen un ajuste propio que decide adónde van sus enlaces, y es lo primero que hay que cambiar:

- **Teams:** *Configuración › Archivos y vínculos › Preferencia de apertura de vínculos*: elige el navegador predeterminado.
- **Outlook clásico:** *Archivo › Opciones › Avanzado › Abrir hipervínculos de Outlook en*: elige *Explorador predeterminado*.

Microsoft cambia estos menús de lugar; si no están ahí, busca «abrir vínculos» o «hipervínculos».

Lo que queda después es un canal que usan algunas aplicaciones de Microsoft (y los widgets y la búsqueda de Windows) para enviar enlaces **directamente a Edge**, saltándose el navegador predeterminado. Windows 11 ya no deja que otra aplicación se ponga en medio, así que ningún selector de navegador puede interceptarlos. Cuando uno de esos enlaces llega envuelto en un SafeLink, TaBear lo desenvuelve; el resto depende de Microsoft.

## El selector no aparece, no pasa nada

- **TaBear no está funcionando.** Busca su ícono en la bandeja (detrás de la flecha `^` en Windows) o en la barra de menús. Si no está, abre TaBear desde el menú Inicio, desde Aplicaciones o desde tu lista de apps en Linux.
- **Hay una regla para ese enlace.** Se abrió directamente en un navegador que quizás quedó detrás de otras ventanas. Con el aviso activado verás *Una regla decidió por …*; revisa **Ajustes › Reglas**.
- **En Mac, se está ejecutando desde la imagen de disco.** Muévelo a Aplicaciones y ábrelo desde ahí.

## No veo el ícono en la bandeja (Windows)

Está entre los íconos ocultos, detrás de la `^` a la derecha de la barra de tareas. Windows deja ahí cada aplicación nueva hasta que la arrastras a la barra, o la activas en Configuración de Windows › Personalización › Barra de tareas › Otros iconos de la bandeja del sistema.

Cerrar la ventana de ajustes nunca detiene TaBear; solo **Salir** en el menú de la bandeja lo hace.

## Un navegador no aparece en el selector

1. **Ajustes › Navegadores › Volver a buscar.** Útil si lo instalaste después de TaBear.
2. Revisa que no esté **oculto**, o usa **Mostrar todo** para devolver al selector todo lo que ocultaste.
3. Si el sistema no lo registra (navegadores portables, versiones de desarrollo), **agrégalo a mano**. Consulta [[Navegadores y perfiles|Navegadores-y-perfiles]].

Si un navegador conocido no se detecta, [abre un reporte](https://github.com/rgment-dev/LinkUnbound/issues/new) con su nombre y versión.

## Falta un perfil, o está mal

Se detectan los perfiles de los navegadores basados en Chromium y de Firefox y sus parientes. Un perfil nuevo aparece la próxima vez que se abre el selector; si no, abre el navegador en **Ajustes › Navegadores** y revisa que el perfil no esté oculto, o usa **Volver a buscar**. Para crear uno, usa **Nuevo perfil**, que abre el gestor de perfiles del propio navegador. Safari siempre aparece como un solo destino. Consulta [[Navegadores y perfiles|Navegadores-y-perfiles#crear-un-perfil]].

## Una regla no hace lo que esperaba

Recuerda el orden (más en [[Reglas]]):

1. Una regla **desde una aplicación** gana sobre cualquier regla de dirección.
2. Luego la más precisa: **URL exacta**, después **subdominio**, después **sitio**.

Así que si `docs.google.com` se abre en Brave cuando esperabas Chrome, revisa si hiciste clic en una aplicación que tiene una regla *Desde*. El aviso (*Una regla decidió por …*) nombra la regla que decidió cada vez; actívalo en **Ajustes › Aplicación** si está apagado.

**Deshacer** en ese aviso borra la regla que decidió.

## Un navegador no abre en privado

O no tiene modo privado, o TaBear no conoce su argumento. En un navegador personalizado, completa el **Argumento de ventana privada** en **Ajustes › Navegadores**: abre el navegador y luego sus **Opciones avanzadas**.

## Mensajes que puedes ver

| Mensaje | Qué significa |
| :-- | :-- |
| *El navegador no arrancó* | El programa no se pudo iniciar. Revisa su ruta en **Ajustes › Navegadores** |
| *Ese navegador ya no está configurado* | Una regla apunta a un navegador que se eliminó. Cambia la regla |
| *El perfil … ya no existe* | El perfil se borró en su navegador. Corrige la regla en **Ajustes › Reglas**, que la marca |
| *No se pudieron leer tus reglas* | `rules.json` está dañado. Los enlaces preguntarán hasta que se arregle; mira más abajo |
| *No se pudo guardar la regla* | No se pudo escribir en la carpeta de datos. Revisa que el disco no esté lleno y que la carpeta sea tuya |
| *Ningún navegador que ofrecer. Agrega uno en Ajustes.* | Todos los navegadores están ocultos o no se detectó ninguno |

Si `rules.json` está dañado, cierra TaBear, abre el archivo en un editor de texto y busca el problema (o restaura un respaldo), o usa **Ajustes › Mantenimiento › Restablecer la configuración** para empezar de cero. Un `preferences.json` que no se puede leer se aparta como `preferences.unread.json` y se usan los valores por defecto.

## Windows muestra advertencias al instalar

El instalador de GitHub está firmado con un certificado autofirmado. Elige **Conservar** en el navegador y **Más información › Ejecutar de todas formas** en SmartScreen. Solo pasa una vez. Para evitarlo, instala desde [Microsoft Store](https://apps.microsoft.com/detail/9N9F7C8Q43KC). Consulta [[Instalación]].

## Linux

### El atajo ya no abre TaBear

En Wayland el atajo lo guarda el portal de tu escritorio, no TaBear. Cuando el portal se reinicia (después de una actualización del sistema, por ejemplo), el atajo que guardaba se va con él. TaBear lo vuelve a pedir apenas el portal regresa; si no lo logra, **Ajustes › Aplicación** dice *El atajo se desconectó y ya no abre TaBear*: presiona **Reconectar**, y puede que tu escritorio te pida confirmarlo otra vez.

Si el portal mismo quedó trabado, suele bastar con reiniciarlo y luego presionar **Reconectar**:

```bash
systemctl --user restart xdg-desktop-portal
```

### No hay atajo en Ubuntu 24.04

GNOME 46 no ofrece atajos globales a las apps, y TaBear no se salta Wayland para tomar uno. **Ajustes › Aplicación** te lo dice y ofrece **Copiar el comando**: crea un atajo en **Configuración › Teclado › Atajos personalizados** con el comando `linkunbound-shell`. Si lo ejecutas con TaBear ya funcionando, se abre la ventana de ajustes.

### El atajo muestra una notificación en vez de los ajustes

Si la ventana de ajustes ya está abierta detrás de otras ventanas, Wayland no deja que una app se ponga al frente por su cuenta. En GNOME 46 y 48 y en KDE Plasma, TaBear muestra entonces una notificación, *Los ajustes de TaBear ya están abiertos*: haz clic en ella para traerlos al frente.

### La ventana de ajustes sale negra o en blanco

Pasa con el driver propio de NVIDIA y WebKitGTK. TaBear ya evita al culpable habitual cuando ve ese driver, y si la ventana igual falla tres veces en dos minutos, pasa sola a un modo seguro y lo mantiene hasta la próxima versión. Si aun así sale negra, fuerza el modo seguro: cierra la ventana de ajustes, elige **Salir** en el menú de la bandeja y asegúrate de que ninguna de las dos partes quede funcionando (`pkill -f linkunbound-settings; pkill -f linkunbound-shell`). Luego abre TaBear desde una terminal con:

```bash
LINKUNBOUND_SAFE_GRAPHICS=1 linkunbound-shell &
```

Si eso lo arregla, déjalo para todas las sesiones agregando la línea `LINKUNBOUND_SAFE_GRAPHICS=1` a `~/.config/environment.d/tabear.conf` y volviendo a iniciar sesión. `LINKUNBOUND_SAFE_GRAPHICS=0` apaga todos los ajustes gráficos.

### No veo el ícono en la bandeja (Linux)

El ícono es un StatusNotifierItem. KDE Plasma lo muestra, y en GNOME necesita la extensión AppIndicator: Ubuntu la trae activada; en Debian o Fedora con GNOME instala `gnome-shell-extension-appindicator` y actívala en Extensiones. Sin ella TaBear sigue recibiendo enlaces, y al abrirlo desde la lista de apps aparece la ventana de ajustes.

### X11 y Wayland se comportan distinto

TaBear funciona en los dos, pero Wayland le deja saber a una app menos del resto de la pantalla, y TaBear no le da la vuelta:

| | Wayland | X11 |
| :-- | :-- | :-- |
| Dónde se abre el selector | En el centro de la pantalla | Junto al puntero, o al centro si lo eliges |
| El atajo global | Por el portal del escritorio, que te pide confirmarlo | De inmediato, sin preguntar |
| Traer los ajustes al frente | A veces con una notificación (mira arriba) | De inmediato |

Para saber cuál usas, ejecuta `echo $XDG_SESSION_TYPE`. Donde tu distribución todavía ofrece una sesión X11 (Ubuntu 24.04, por ejemplo), la eliges en la pantalla de inicio de sesión, desde el botón del engranaje; GNOME 49 y más nuevo solo usan Wayland.

## Armar un informe

1. Abre **Ajustes › Mantenimiento › Si algo va mal** y presiona **Ver informe**.
2. **Guardar informe…**, dentro del informe, escribe un archivo de texto plano, en inglés, con la versión de TaBear, tu sistema, el estado del registro, tus navegadores, preferencias, reglas y los errores recientes. **No contiene las direcciones que visitas.** El mensaje en pantalla dice dónde quedó. Si prefieres pegarlo, usa **Copiar informe**.
3. Léelo: es texto plano. Nombra los sitios para los que tienes reglas; quita lo que prefieras no compartir.
4. [Abre un reporte](https://github.com/rgment-dev/LinkUnbound/issues/new) y adjúntalo.

En el reporte, cuéntanos:

- tu sistema y su versión (en Linux, también el escritorio y si es Wayland o X11);
- la versión de TaBear (en **Ajustes › Acerca de**) y de dónde la instalaste (Store, winget, GitHub, Homebrew, `.deb` o `.rpm`);
- qué hiciste, qué esperabas y qué pasó en cambio;
- la aplicación de donde vino el enlace y el navegador que esperabas.

Para problemas de seguridad, no abras un reporte público: consulta [SECURITY.md](https://github.com/rgment-dev/LinkUnbound/blob/main/SECURITY.md).
