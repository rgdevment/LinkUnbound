# Ajustes

Abre la ventana de ajustes con doble clic en el ícono de la bandeja (o de la barra de menús), con **clic derecho › Ajustes**, o con el atajo global **`Alt+Shift+L`**. En Linux basta un clic en el ícono de la bandeja, y abrir TaBear desde la lista de apps hace lo mismo. Tiene seis páginas y **Acerca de**, al pie de la barra lateral, y abre en **Navegadores**.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-browsers-es-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-browsers-es-light.png" alt="La ventana de ajustes en la página Navegadores"/>
  </picture>
</p>

Cerrar la ventana no detiene TaBear: el residente sigue recibiendo los enlaces.

## Navegadores

Los navegadores detectados y los que agregaste, en el orden del selector; la organización del selector (perfiles agrupados o por separado, nombres cortos), una pantalla por navegador con sus perfiles, colores, predeterminado y teclas, **Nuevo perfil**, **Agregar un navegador**, **Mostrar todo** y **Volver a buscar**. Consulta [[Navegadores y perfiles|Navegadores-y-perfiles]].

## Reglas

Todas las reglas, el navegador que abre cada una y **Agregar regla**. Todo sobre ellas está en [[Reglas]].

## Predeterminadas

Si el sistema le está enviando los enlaces a TaBear, tipo por tipo, y los botones para lograrlo.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-defaults-es-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-defaults-es-light.png" alt="Ajustes › Predeterminadas en Windows: el estado arriba, los tres pasos y qué abre cada tipo hoy"/>
  </picture>
</p>

- **Arriba, el estado**: *TaBear recibe todos tus enlaces*, o cuántos tipos recibe y cuántos faltan. Cuentan los enlaces (`http`, `https`) y las páginas web (`.html`, `.xhtml` y, en Windows, también `.htm`).
- **El botón para elegir TaBear**, con sus tres pasos:
    - **Windows**: **Abrir TaBear en Configuración de Windows** abre la página de TaBear en Configuración › Aplicaciones › Aplicaciones predeterminadas, no la lista general. Ahí presionas *Establecer predeterminado*, que es un botón de Windows, y al volver TaBear comprueba cada tipo.
    - **Mac**: **Usar TaBear para todo**. macOS pregunta una sola vez si cambias el navegador: elige *Usar TaBear*. Los archivos `.html` y `.xhtml` se fijan sin preguntar.
    - **Linux**: **Fijar todo ahora** lo deja al instante en tus aplicaciones predeterminadas (`mimeapps.list`), sin diálogos.
- **Comprobar ahora**, cuando ya recibe todo, vuelve a mirar cada tipo.
- **Qué abre cada tipo hoy**: una fila por tipo (`http`, `.html`, `.svg`, `.pdf`…) con la app que lo abre hoy, o *TaBear te pregunta*. Los que no cuentan para recibir los enlaces van marcados como *opcional*. **Cambiar en Windows** lleva a TaBear ese tipo; en Mac y Linux, **Fijar** aparece junto a los enlaces y las páginas web, y los opcionales se eligen en el sistema. En Linux cada tipo también se puede devolver por separado, y si otro programa lo cambia después, aquí aparece quién lo tiene.
- **En el selector, también** (Windows): bajo cada tipo de archivo, las apps que Windows ofrece para él. Las que marques aparecen en el selector de TaBear junto a tus navegadores cuando abres un archivo de ese tipo; la fila de arriba sigue diciendo con qué lo abre el sistema. Ninguna aparece hasta que la marques.
- El correo (`mailto`) queda fuera: TaBear elige navegador, no cliente de correo.
- **Teams y Outlook** (Windows): algunas apps de Microsoft abren Edge sin pasar por el predeterminado. Se cambia en la propia app: Configuración › Archivos y vínculos › Navegador predeterminado. **Cómo** explica el porqué. Consulta [[Solución de problemas|Solución-de-problemas#teams-u-outlook-abren-edge]].
- **Dejar de ser el navegador predeterminado** (Mac y Linux, cuando TaBear tiene algún tipo): los enlaces vuelven al navegador que los tenía.

### Cuando los enlaces no llegan

Si algo anda mal con el registro, la página empieza con **TaBear no está recibiendo los enlaces** y el motivo, con el botón que lo arregla:

| Motivo | Qué hacer |
| :-- | :-- |
| *El registro apunta a otra copia de TaBear* | **Reparar**: hace que el sistema apunte a esta copia |
| *El registro apunta a la ventana de ajustes, que no sabe abrir un enlace* | **Reparar** |
| *Falta el programa que abre los enlaces* | La instalación quedó incompleta: **Descargar de nuevo** y reinstalar |
| *Estás ejecutando TaBear desde la imagen de disco o desde una copia en cuarentena* (Mac) | Arrástralo a Aplicaciones y ábrelo desde ahí |
| *Estás ejecutando una copia que no se instaló desde un paquete* (Linux) | Instala el paquete `.deb` o `.rpm`: el sistema solo envía los enlaces a la copia instalada. Consulta [Instalación](Instalación#linux-beta) |
| *Estás ejecutando una copia recién compilada* (desarrolladores) | **Registrar esta copia igualmente**, sabiendo que los enlaces dejan de abrirse si mueves o limpias la carpeta |

En Mac, si LinkUnbound 1.x sigue instalado, esta página también ofrece **Quitar la versión anterior**. Consulta [[Si vienes de la 1.x|Si-vienes-de-la-1.x]].

## Apariencia

| Sección | Ajuste | Opciones |
| :-- | :-- | :-- |
| Tema | **Tema** | Automático (sigue al sistema), Claro, Oscuro |
| | **Contraste alto** | Texto más marcado, bordes visibles y el selector siempre opaco |
| Texto | **Tamaño del texto** | Pequeño, Normal o Grande, en el selector y en los ajustes |
| | **Fuente** | La del sistema o cualquiera instalada en el equipo |
| Selector | **Estilo** | TaBear, Clásico, Mosaico, Compacto, Teclas o Texto, con Vista previa. Consulta [[El selector|El-selector#seis-estilos]] |
| | **Densidad** | Compacta, Normal o Amplia: cuánto mide cada fila o tarjeta. Compacto no la usa |
| | **Dónde aparece** | Junto al puntero o Al centro, en la pantalla donde está el puntero. En Wayland decide el escritorio, así que la opción queda desactivada |

**Restablecer la apariencia** vuelve todo a lo predeterminado.

## Aplicación

| Sección | Ajuste | Opciones |
| :-- | :-- | :-- |
| Idioma | **Idioma de la aplicación** | Automático, Español, Inglés |
| Inicio | **Iniciar con el sistema** | El primer enlace de cada sesión se abre al instante. En Windows también se puede desactivar en Configuración › Aplicaciones › Inicio; en Mac, en Ajustes del Sistema › General › Ítems de inicio. En Linux pasa por el portal Background de tu escritorio donde lo ofrece, que puede pedirte confirmarlo, o si no por una entrada en `~/.config/autostart/`; las aplicaciones de inicio de tu escritorio lo muestran |
| Acceso rápido | **Atajo para abrir los ajustes** | Presiona el botón y luego la combinación que quieras. *Desactivado* lo quita. Si otra aplicación ya la usa, te avisa. En Linux con Wayland lo guarda tu escritorio y te pide confirmarlo, y la página muestra la combinación que dejó. Consulta [Solución de problemas](Solución-de-problemas#linux) |
| Actualizaciones | **Buscar versiones nuevas en segundo plano** | Cada seis horas, sin abrir esta ventana. Consulta [[Actualizaciones]] |
| | **Instalar las actualizaciones solas** | En una copia que se actualiza a sí misma: cuando el selector no está a la vista; TaBear se reinicia solo. Necesita la búsqueda en segundo plano |
| Cuando una regla decide | **Avisar cuando una regla abre sin preguntar** | El aviso breve con *Deshacer*. Consulta [[Reglas|Reglas#cuando-una-regla-decide]] |

El idioma automático es español si tu sistema está en cualquier variante de español, e inglés en los demás casos.

## Mantenimiento

Las dos acciones que destruyen algo, cada una con confirmación:

- **Restablecer la configuración**: borra todas las reglas y todos los navegadores, incluidos los que agregaste y las copias de versiones anteriores, y vuelve a buscar navegadores. No se puede deshacer.
- **Quitar TaBear de Windows**: deja de ofrecerse como navegador; es posible que tengas que elegir otro predeterminado en la Configuración de Windows. En Mac es **Dejar de ser el navegador predeterminado**: los enlaces vuelven al navegador que los tenía antes (Safari si no recuerda ninguno), después de que macOS te pida confirmación. En Linux también es **Dejar de ser el navegador predeterminado**: los enlaces vuelven al navegador que los tenía antes.

## Acerca de

- La **versión**, y la **actualización** cuando la hay: *Versión 2.x disponible*, **Actualizar** o **Buscar ahora**. Consulta [[Actualizaciones]].
- **Recibir versiones candidatas**: llegan antes y están menos probadas. Puedes volver a las estables cuando quieras.
- **Si algo va mal › Guardar informe…**: el informe de diagnóstico. Consulta [[Solución de problemas|Solución-de-problemas#armar-un-informe]].
- **Avisos de terceros** y **Textos de las licencias**: las licencias de todo lo que incluye TaBear, legibles sin conexión.
- Enlaces al código fuente, para informar un problema, a la política de privacidad y a las formas de apoyar el proyecto.
