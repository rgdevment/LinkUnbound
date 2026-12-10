# Primeros pasos

tabear solo ve un enlace cuando el sistema se lo envía, así que lo único que hay que hacer después de instalarlo es convertirlo en el **navegador predeterminado**. Al abrir tabear a mano, desde el menú Inicio o desde Aplicaciones, aparece su ventana de ajustes; la página **Predeterminadas** es donde se hace. Ahí ves, tipo por tipo, qué app abre hoy los enlaces y las páginas web.

## Hazlo navegador predeterminado

### Windows

Windows no deja que ninguna aplicación se haga predeterminada por sí misma: la eliges tú en la Configuración de Windows.

1. En los ajustes de tabear, página **Predeterminadas**, presiona **Abrir tabear en Configuración de Windows**.
2. Windows se abre en la página de tabear en Configuración › Aplicaciones › Aplicaciones predeterminadas, no en la lista general. Presiona **Establecer predeterminado**.
3. En esa misma página de Windows también puedes elegirlo para `.pdf`, `.svg` y otros tipos opcionales, si quieres que pasen por el selector. En tabear, **Cambiar en Windows** junto a cada tipo te lleva ahí.

De vuelta en tabear, la página comprueba cada tipo y dice *tabear recibe todos tus enlaces*, o cuántos tipos faltan.

Una copia de Microsoft Store la registra su paquete, así que se elige en **Configuración › Aplicaciones › Aplicaciones predeterminadas** de Windows.

### macOS

1. En los ajustes de tabear, página **Predeterminadas**, presiona **Usar tabear para todo**.
2. macOS te pide confirmación una sola vez: elige **Usar «tabear»**.

Listo. Los archivos `.html` y `.xhtml` locales también pasan por tabear; los `.svg`, solo si lo eliges para ellos en el Finder.

Si el botón no funciona, puedes hacer lo mismo desde **Ajustes del Sistema › Escritorio y Dock › Navegador web por omisión**.

### Linux

1. En los ajustes de tabear, página **Predeterminadas**, presiona **Fijar todo ahora**.
2. tabear toma al instante el puesto de navegador web de tu cuenta en tus aplicaciones predeterminadas (`mimeapps.list`), para `http`, `https`, `.html` y `.xhtml`, sin diálogos, y recuerda el navegador que lo tenía.
3. Cada tipo se puede fijar o devolver por separado con **Fijar**. Si otro programa lo cambia después, la página muestra quién lo tiene.

No hay contraseña ni permiso de por medio: es un ajuste de tu propia cuenta. **Dejar de ser el navegador predeterminado** les devuelve los enlaces al navegador que los tenía.

## Tu primer enlace

Haz clic en un enlace en cualquier parte: un correo, un chat, un documento, una terminal. El [[selector|El-selector]] aparece junto al puntero y muestra la dirección, la aplicación de donde vino el enlace y tus navegadores con sus perfiles.

- Presiona la tecla de un navegador o perfil (`1`–`9`, y luego letras) o haz clic en él para abrir el enlace ahí.
- Mantén **Shift** para abrirlo en una ventana privada.
- Presiona **`Esc`** para cerrar el selector sin abrir nada.

Cuando notes que siempre respondes lo mismo para un sitio o una aplicación, crea una [[regla|Reglas]]: en el selector, elige un alcance como *Todo el sitio* o *Desde Slack* antes de presionar el navegador. Desde ahí, esos enlaces se abren directamente.

## Dónde vive la aplicación

tabear funciona en segundo plano, en la **bandeja del sistema** en Windows y Linux y en la **barra de menús** en Mac. No aparece en el Dock ni en la barra de tareas.

- **Doble clic** en el ícono, o **clic derecho › Ajustes**, abre la ventana de ajustes.
- **Clic derecho › Salir** lo detiene. Cerrar la ventana de ajustes *no* lo detiene: la parte que recibe los enlaces sigue funcionando.
- El atajo global **`Alt+Shift+L`** (en Mac, `⌥⇧L`) abre los ajustes desde cualquier lugar. En Linux con Wayland, tu escritorio te pide confirmarlo primero. Puedes cambiarlo en [[Ajustes|Ajustes#aplicación]].

En Windows, un ícono nuevo de la bandeja empieza en el área oculta detrás de la flecha **`^`**, a la derecha de la barra de tareas. Arrástralo a la barra, o actívalo en Configuración de Windows › Personalización › Barra de tareas › Otros iconos de la bandeja del sistema.

En Linux, un clic en el ícono abre los ajustes. GNOME muestra el ícono solo con la extensión AppIndicator, que Ubuntu trae activada; sin ella, abre tabear desde la lista de apps. Consulta [[Solución de problemas|Solución-de-problemas#linux]].

Con **Aplicación › Iniciar con el sistema** activado, arranca con tu sesión y el primer enlace del día se abre al instante.
