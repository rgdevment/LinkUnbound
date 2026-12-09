# Ajustes

Abre la ventana de ajustes con doble clic en el ícono de la bandeja (o de la barra de menús), con **clic derecho › Ajustes**, o con el atajo global **`Alt+Shift+L`**. En Linux basta un clic en el ícono de la bandeja, y abrir tabear desde la lista de apps hace lo mismo. Tiene seis páginas.

![La ventana de ajustes de tabear](https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-es.png)

Cerrar la ventana no detiene tabear: el residente sigue recibiendo los enlaces.

## Enlaces

Si el sistema le está enviando los enlaces a tabear, y los botones para lograrlo.

- **Navegador predeterminado**: *tabear recibe los enlaces de este equipo*, o *Windows (macOS) todavía no envía los enlaces aquí* (en Linux, *El sistema todavía no envía los enlaces aquí*). En Windows también cuenta las asociaciones que tiene (*7 de 9 asociaciones*: `http`, `https`, `.html`, `.pdf`…).
- **Ofrecerse como navegador** (Windows): si tabear aparece en la lista de navegadores de Windows entre los que puedes elegir. En Linux, donde tabear siempre está en esa lista, el mismo interruptor lo deja como predeterminado de tu cuenta, y al apagarlo los enlaces vuelven al navegador que los tenía.
- **Elegir tabear en Windows › Abrir Configuración** (Windows), **Establecer como navegador predeterminado › Establecer** (Mac) o **Elígelo en la configuración del sistema › Abrir Configuración** (Linux). En Linux, tabear toma el puesto para tu cuenta con `xdg-settings` y `xdg-mime` (`http`, `https`, `.html`, `.xhtml`), recuerda el navegador que lo tenía y abre las Aplicaciones predeterminadas de tu escritorio para que lo compruebes. Consulta [[Primeros pasos|Primeros-pasos]].
- **Por qué Teams y Outlook abren Edge**: una explicación que aparece en Windows y que puedes descartar. Consulta [[Solución de problemas|Solución-de-problemas#teams-u-outlook-abren-edge]].

### Cuando los enlaces no llegan

Si algo anda mal con el registro, la página empieza con **tabear no está recibiendo los enlaces** y el motivo, con el botón que lo arregla:

| Motivo | Qué hacer |
| :-- | :-- |
| *El registro apunta a otra copia de tabear* | **Reparar**: hace que el sistema apunte a esta copia |
| *El registro apunta a la ventana de ajustes, que no sabe abrir un enlace* | **Reparar** |
| *Falta el programa que abre los enlaces* | La instalación quedó incompleta: **Descargar de nuevo** y reinstalar |
| *Estás ejecutando tabear desde la imagen de disco o desde una copia en cuarentena* (Mac) | Arrástralo a Aplicaciones y ábrelo desde ahí |
| *Estás ejecutando una copia que no se instaló desde un paquete* (Linux) | Instala el paquete `.deb` o `.rpm`: el sistema solo envía los enlaces a la copia instalada. Consulta [Instalación](Instalación#linux-beta) |
| *Estás ejecutando una copia recién compilada* (desarrolladores) | **Registrar esta copia igualmente**, sabiendo que los enlaces dejan de abrirse si mueves o limpias la carpeta |

En Mac, si LinkUnbound 1.x sigue instalado, esta página también ofrece **Quitar la versión anterior**. Consulta [[Si vienes de la 1.x|Si-vienes-de-la-1.x]].

## Reglas

Todas las reglas, el navegador que abre cada una y **Agregar regla**. Todo sobre ellas está en [[Reglas]].

## Navegadores

Los navegadores detectados y los que agregaste; ordenar, ocultar, duplicar, editar, agregar y **Volver a buscar navegadores**. Consulta [[Navegadores y perfiles|Navegadores-y-perfiles]].

## Aplicación

| Sección | Ajuste | Opciones |
| :-- | :-- | :-- |
| Apariencia | **Tema** | Automático (sigue al sistema), Claro, Oscuro |
| | **Idioma** | Automático, Español, Inglés |
| | **Selector** | tabear, Clásico, Mosaico o Compacto, con Vista previa. Consulta [[El selector|El-selector#cuatro-estilos]] |
| Inicio | **Iniciar con el sistema** | El primer enlace de cada sesión se abre al instante. En Windows también se puede desactivar en Configuración › Aplicaciones › Inicio; en Mac, en Ajustes del Sistema › General › Ítems de inicio. En Linux pasa por el portal Background de tu escritorio donde lo ofrece, que puede pedirte confirmarlo, o si no por una entrada en `~/.config/autostart/`; las aplicaciones de inicio de tu escritorio lo muestran |
| Acceso rápido | **Atajo para abrir los ajustes** | Presiona el botón y luego la combinación que quieras. *Desactivado* lo quita. Si otra aplicación ya la usa, te avisa. En Linux con Wayland lo guarda tu escritorio y te pide confirmarlo, y la página muestra la combinación que dejó. Consulta [Solución de problemas](Solución-de-problemas#linux) |
| Actualizaciones | **Buscar versiones nuevas en segundo plano** | Cada seis horas, sin abrir esta ventana. Consulta [[Actualizaciones]] |
| Cuando una regla decide | **Avisar cuando una regla abre sin preguntar** | El aviso breve con *Deshacer*. Consulta [[Reglas|Reglas#cuando-una-regla-decide]] |

El idioma automático es español si tu sistema está en cualquier variante de español, e inglés en los demás casos.

## Mantenimiento

Las dos acciones que destruyen algo, cada una con confirmación:

- **Restablecer la configuración**: borra todas las reglas y todos los navegadores, incluidos los que agregaste, y vuelve a buscar navegadores. No se puede deshacer.
- **Quitar tabear de Windows**: deja de ofrecerse como navegador; es posible que tengas que elegir otro predeterminado en la Configuración de Windows. En Mac es **Dejar de ser el navegador predeterminado**: los enlaces vuelven al navegador que los tenía antes (Safari si no recuerda ninguno), después de que macOS te pida confirmación. En Linux también es **Dejar de ser el navegador predeterminado**: los enlaces vuelven al navegador que los tenía antes.

## Acerca de

- La **versión**, y la **actualización** cuando la hay: *Versión 2.x disponible*, **Actualizar** o **Buscar ahora**. Consulta [[Actualizaciones]].
- **Recibir versiones candidatas**: llegan antes y están menos probadas. Puedes volver a las estables cuando quieras.
- **Si algo va mal › Guardar informe…**: el informe de diagnóstico. Consulta [[Solución de problemas|Solución-de-problemas#armar-un-informe]].
- **Avisos de terceros** y **Textos de las licencias**: las licencias de todo lo que incluye tabear, legibles sin conexión.
- Enlaces al código fuente, para informar un problema, a la política de privacidad y a las formas de apoyar el proyecto.
