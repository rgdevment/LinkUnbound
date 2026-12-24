# Navegadores y perfiles

## Qué detecta TaBear

Al iniciar, TaBear le pregunta al sistema qué navegadores hay instalados: el registro en Windows, Launch Services en Mac y las aplicaciones de escritorio en Linux. Cualquier navegador que el sistema conozca aparece, con su ícono. No hay que configurar nada.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgment-dev/LinkUnbound/main/resources/assets/screenshots/settings-browsers-es-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgment-dev/LinkUnbound/main/resources/assets/screenshots/settings-browsers-es-light.png" alt="Ajustes › Navegadores: Chrome, Edge y Firefox en el orden del selector, cada uno con su asa, sus perfiles y teclas, y su interruptor"/>
  </picture>
</p>

También lee los **perfiles** de cada navegador, con los nombres que les diste, en Windows, Mac y Linux:

| Familia | De dónde salen | Qué se lee |
| :-- | :-- | :-- |
| **Chromium** (Chrome, Edge, Brave, Vivaldi, Opera, Chromium y otros) | `Local State` | Nombre y carpeta; en Chrome, también el color y, si el perfil inició sesión, la foto de la cuenta |
| **Firefox** y sus parientes (LibreWolf, Waterfox, Zen…) | `profiles.ini` y el gestor nuevo de perfiles de Firefox | Nombre y carpeta |
| **Safari** | — | Un solo destino: Safari no deja que otra aplicación abra un perfil concreto |
| **Arc** | — | Un solo destino: sus perfiles no se leen |

Donde el navegador no trae color, TaBear le asigna uno que puedes cambiar. El correo y el nombre de la cuenta nunca se leen. Cada canal lee sus propios perfiles, así que Chrome Beta no ofrece los de Chrome. Un Chromium que agregaste a mano (una copia portable, una instalación de Scoop) también lista sus perfiles, leídos de su `--user-data-dir=` o de la carpeta de datos que está junto al programa.

Un perfil que acabas de crear aparece la próxima vez que se abre el selector: TaBear nota que cambió el archivo de perfiles y vuelve a leerlo.

## Ajustes › Navegadores

Ajustes abre en esta página. La lista va en el orden del selector: arrastra un navegador por su asa para moverlo, presiona **`↑`** **`↓`** en el asa, o haz clic en ella y elige **Subir** o **Bajar**. Cada fila dice cuántos perfiles tiene y sus teclas (*4 perfiles · teclas 1 a 4*) o cuántos muestra (*2 de 3 perfiles*) y, cuando corresponde, *sin ventana privada* o *Agregado por ti*. Su interruptor lo muestra en el selector o lo oculta.

Junto a la lista eliges cómo se muestran los perfiles de un mismo navegador:

- **Agrupados**: cada navegador ocupa un lugar, abre su perfil predeterminado y ofrece los demás al lado. Consulta [[El selector|El-selector#perfiles-agrupados-y-n]].
- **Por separado**: cada perfil ocupa su propio lugar.

El selector usa nombres cortos: *Google Chrome* se muestra como *Chrome*. En Ajustes siempre ves el nombre completo, y en la pantalla de cada navegador puedes escribir otro para el selector. **Ver en el selector**, bajo la lista, muestra cómo queda todo.

**Mostrar todo**, cuando hay algo oculto, lo devuelve al selector, y **Volver a buscar** relee el sistema (más abajo).

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgment-dev/LinkUnbound/main/resources/assets/screenshots/settings-browser-es-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgment-dev/LinkUnbound/main/resources/assets/screenshots/settings-browser-es-light.png" alt="La pantalla de Google Chrome: su interruptor y su nombre en el selector, sus cuatro perfiles con sus asas, el predeterminado y las teclas, «Nuevo perfil» y las opciones avanzadas"/>
  </picture>
</p>

## La pantalla de un navegador

Abre un navegador para ver sus perfiles y opciones. Con cada **perfil** puedes:

- **Subirlo o bajarlo** con su asa, como en la lista de navegadores: es el orden en que aparece en el selector.
- **Ocultarlo** del selector con su interruptor, sin borrarlo. Un perfil que nunca usas para enlaces deja de ocupar una tecla.
- **Hacerlo predeterminado** desde el menú de su asa, con **Hacer predeterminado**: es el que abre el navegador cuando los perfiles van agrupados. Lleva la etiqueta *Predeterminado*.
- **Cambiarle el color** con un clic en su círculo. Es el que lo distingue en el selector cuando no tiene foto.
- **Darle su propia tecla**, en la casilla de su fila. Si la dejas vacía, usa la que le toca: `1`–`9`, luego `Q W E R T Y`, `A S D F G H` y `Z X C V B N`. Dos perfiles no pueden compartir tecla.

Bajo cada perfil se ve su carpeta, y al apuntarlo dice de dónde salió su color: *color de Chrome*, *foto de la cuenta* o *color asignado por TaBear*.

Con el **navegador** puedes:

- **Ocultarlo** del selector, con todos sus perfiles, con el interruptor junto a su nombre.
- **Cambiar su nombre en el selector**.
- **Darle una tecla**, si no tiene perfiles.
- Abrir **Opciones avanzadas** para cambiar su ruta, argumentos adicionales, argumento de ventana privada e ícono. La ruta del ejecutable de un navegador detectado le pertenece a la detección; un nuevo escaneo la restauraría.
- **Duplicarlo**, también ahí, para tener el mismo navegador dos veces con argumentos distintos, por ejemplo Chrome con `--new-window`.
- **Eliminarlo**, solo si lo agregaste tú. Las reglas que apuntaban a él quedan sin destino y volverán a preguntarte.

Un navegador con un solo perfil aparece en el selector solo con su nombre.

## Crear un perfil

TaBear no crea perfiles: los guarda el navegador. En Chromium y Firefox, **Nuevo perfil** abre una guía de tres pasos y su botón abre el gestor de perfiles del propio navegador. Crea el perfil ahí, con el nombre y el color que quieras, y vuelve a la ventana de ajustes: TaBear relee los perfiles al recuperar el foco y marca los nuevos con la etiqueta *Nuevo*. Ya están en el selector.

**Administrar en …** abre ese mismo gestor para renombrar o borrar perfiles.

## Ventanas privadas

TaBear conoce el argumento de ventana privada que espera cada familia:

| Familia | Argumento |
| :-- | :-- |
| Microsoft Edge | `-inprivate` |
| Firefox, LibreWolf, Waterfox, Zen | `-private-window` |
| Opera | `--private` |
| Chrome, Chromium, Brave, Vivaldi, Thorium, ungoogled-chromium y Arc en Windows | `--incognito` |

Un navegador que no reconoce se queda **sin** ventana privada en vez de recibir un argumento adivinado: uno equivocado no se ignora (Chromium lo lee como una dirección y Firefox abre una página de error). A un navegador personalizado puedes darle su propio argumento.

En Mac, Arc se queda sin ventana privada: TaBear solo puede entregarle el enlace.

## Agregar un navegador a mano

**Agregar un navegador**, arriba en la página, pide:

| Campo | Qué poner |
| :-- | :-- |
| **Nombre** | Cómo aparece en el selector |
| **Ruta del ejecutable** (Windows y Linux) / **Ruta de la aplicación (.app)** (Mac) | El programa a iniciar, por ejemplo `C:\Tools\MiNavegador\browser.exe` o `/Applications/MiNavegador.app` |
| **Argumentos adicionales** | Lo que se agrega antes del enlace. Pon entre comillas los argumentos que lleven espacios |
| **Argumento de ventana privada** | `--incognito`, `-private-window`… Déjalo vacío en Chrome, Edge, Brave, Vivaldi, Opera o Firefox: se pone solo. Sin él, otro navegador no puede abrir en privado desde el selector |
| **Ruta de ícono personalizado** | Opcional, un archivo de imagen |
| **Tecla en el selector** | Opcional; vacía, usa la que le toca |

Útil para navegadores portables, versiones de desarrollo o un navegador que el sistema no registra. El formulario incluye ejemplos de argumentos: `--profile-directory="Profile 1"` para un perfil de Chromium, `--user-data-dir=…` para un navegador aparte con su propio historial, o `-P "Trabajo"` para un perfil de Firefox.

## ¿Instalaste un navegador nuevo?

**Ajustes › Navegadores › Volver a buscar** vuelve a leer el sistema y dice cuántos son nuevos y cuántos ya no están. Lo que ocultaste sigue oculto; para verlo de nuevo, usa **Mostrar todo**. Se conservan los nombres, argumentos, íconos, colores y el orden que les diste, y también los navegadores que agregaste a mano.

## Si desaparece un perfil

Si borras un perfil al que apunta una regla, la regla se marca en **Ajustes › Reglas** y el siguiente enlace que cubría vuelve a preguntarte en qué navegador abrirlo. Abrir un perfil borrado nunca lo vuelve a crear. Cambia o elimina la regla en **Ajustes › Reglas**.
