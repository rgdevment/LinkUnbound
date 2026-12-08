# Solución de problemas

## Los enlaces siguen abriéndose en mi navegador de antes

tabear todavía no es el navegador predeterminado, o algo le quitó ese rol.

1. Abre **Ajustes › Enlaces**. Si dice *Windows (macOS) todavía no envía los enlaces aquí*, sigue [[Primeros pasos|Primeros-pasos]].
2. Si dice **tabear no está recibiendo los enlaces**, el motivo y el botón que lo arregla están ahí mismo (normalmente **Reparar**). Consulta [[Ajustes|Ajustes#cuando-los-enlaces-no-llegan]].
3. Algunos navegadores piden volver a ser predeterminados después de una actualización. Si dijiste que sí, vuelve a elegir tabear.

## Teams u Outlook abren Edge

Los dos tienen un ajuste propio que decide adónde van sus enlaces, y es lo primero que hay que cambiar:

- **Teams:** *Configuración › Archivos y vínculos › Preferencia de apertura de vínculos*: elige el navegador predeterminado.
- **Outlook clásico:** *Archivo › Opciones › Avanzado › Abrir hipervínculos de Outlook en*: elige *Explorador predeterminado*.

Microsoft cambia estos menús de lugar; si no están ahí, busca «abrir vínculos» o «hipervínculos».

Lo que queda después es un canal que usan algunas aplicaciones de Microsoft (y los widgets y la búsqueda de Windows) para enviar enlaces **directamente a Edge**, saltándose el navegador predeterminado. Windows 11 ya no deja que otra aplicación se ponga en medio, así que ningún selector de navegador puede interceptarlos. Cuando uno de esos enlaces llega envuelto en un SafeLink, tabear lo desenvuelve; el resto depende de Microsoft.

## El selector no aparece, no pasa nada

- **tabear no está funcionando.** Busca su ícono en la bandeja (detrás de la flecha `^` en Windows) o en la barra de menús. Si no está, abre tabear desde el menú Inicio o desde Aplicaciones.
- **Hay una regla para ese enlace.** Se abrió directamente en un navegador que quizás quedó detrás de otras ventanas. Con el aviso activado verás *Una regla decidió por …*; revisa **Ajustes › Reglas**.
- **En Mac, se está ejecutando desde la imagen de disco.** Muévelo a Aplicaciones y ábrelo desde ahí.

## No veo el ícono en la bandeja (Windows)

Está entre los íconos ocultos, detrás de la `^` a la derecha de la barra de tareas. Windows deja ahí cada aplicación nueva hasta que la arrastras a la barra, o la activas en Configuración de Windows › Personalización › Barra de tareas › Otros iconos de la bandeja del sistema.

Cerrar la ventana de ajustes nunca detiene tabear; solo **Salir** en el menú de la bandeja lo hace.

## Un navegador no aparece en el selector

1. **Ajustes › Navegadores › Volver a buscar navegadores.** Útil si lo instalaste después de tabear.
2. Revisa que no esté **oculto** (dice *oculto del selector*).
3. Si el sistema no lo registra (navegadores portables, versiones de desarrollo), **añádelo a mano**. Consulta [[Navegadores y perfiles|Navegadores-y-perfiles]].

Si un navegador conocido no se detecta, [abre un reporte](https://github.com/rgdevment/LinkUnbound/issues/new) con su nombre y versión.

## Falta un perfil, o está mal

Solo se detectan los perfiles de los navegadores basados en Chromium. Si renombraste o creaste uno, **vuelve a buscar navegadores**. Para los perfiles de Firefox, duplica Firefox y agrega `-P "Nombre del perfil"` como argumento.

## Una regla no hace lo que esperaba

Recuerda el orden (más en [[Reglas]]):

1. Una regla **desde una aplicación** gana sobre cualquier regla de dirección.
2. Luego la más precisa: **URL exacta**, después **subdominio**, después **sitio**.

Así que si `docs.google.com` se abre en Brave cuando esperabas Chrome, revisa si hiciste clic en una aplicación que tiene una regla *Desde*. El aviso (*Una regla decidió por …*) nombra la regla que decidió cada vez; actívalo en **Ajustes › Aplicación** si está apagado.

**Deshacer** en ese aviso borra la regla que decidió.

## Un navegador no abre en privado

O no tiene modo privado, o tabear no conoce su argumento. En un navegador personalizado, completa el **Argumento de ventana privada** en **Ajustes › Navegadores › Editar**.

## Mensajes que puedes ver

| Mensaje | Qué significa |
| :-- | :-- |
| *El navegador no arrancó* | El programa no se pudo iniciar. Revisa su ruta en **Ajustes › Navegadores** |
| *Ese navegador ya no está configurado* | Una regla apunta a un navegador que se eliminó. Cambia la regla |
| *El perfil … ya no existe* | El perfil de Chromium se borró o se renombró. Vuelve a buscar navegadores y corrige la regla |
| *No se pudieron leer tus reglas* | `rules.json` está dañado. Los enlaces preguntarán hasta que se arregle; mira más abajo |
| *No se pudo guardar la regla* | No se pudo escribir en la carpeta de datos. Revisa que el disco no esté lleno y que la carpeta sea tuya |
| *Ningún navegador que ofrecer. Agrega uno en Ajustes.* | Todos los navegadores están ocultos o no se detectó ninguno |

Si `rules.json` está dañado, cierra tabear, abre el archivo en un editor de texto y busca el problema (o restaura un respaldo), o usa **Ajustes › Mantenimiento › Restablecer la configuración** para empezar de cero. Un `preferences.json` que no se puede leer se aparta como `preferences.unread.json` y se usan los valores por defecto.

## Windows muestra advertencias al instalar

El instalador de GitHub está firmado con un certificado autofirmado. Elige **Conservar** en el navegador y **Más información › Ejecutar de todas formas** en SmartScreen. Solo pasa una vez. Para evitarlo, instala desde [Microsoft Store](https://apps.microsoft.com/detail/9N9F7C8Q43KC). Consulta [[Instalación]].

## Armar un informe

1. Abre **Ajustes › Acerca de › Si algo va mal**.
2. **Guardar informe…** escribe un archivo Markdown con la versión de tabear, tu sistema, el estado del registro, tus navegadores, preferencias, reglas y los errores recientes. **No contiene las direcciones que visitas.** El mensaje en pantalla dice dónde quedó.
3. Léelo: es texto plano. Nombra los sitios para los que tienes reglas; quita lo que prefieras no compartir.
4. [Abre un reporte](https://github.com/rgdevment/LinkUnbound/issues/new) y adjúntalo.

En el reporte, cuéntanos:

- tu sistema y su versión;
- la versión de tabear (en **Ajustes › Acerca de**) y de dónde la instalaste (Store, winget, GitHub, Homebrew);
- qué hiciste, qué esperabas y qué pasó en cambio;
- la aplicación de donde vino el enlace y el navegador que esperabas.

Para problemas de seguridad, no abras un reporte público: consulta [SECURITY.md](https://github.com/rgdevment/LinkUnbound/blob/main/SECURITY.md).
