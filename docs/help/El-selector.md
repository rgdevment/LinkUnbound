# El selector

El selector es la ventanita que aparece cuando un enlace no tiene [[regla|Reglas]]: junto al puntero, o al centro de la pantalla si lo prefieres (en Wayland, donde lo ubique tu escritorio). Está pensado para responderse con una tecla y luego quitarse del camino.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/picker-tabear-es-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/picker-tabear-es-light.png" alt="El selector en el estilo TaBear, con los perfiles de Chrome y Firefox agrupados bajo su navegador, el primer destino marcado y, al pie, qué se recuerda, bajo la frase que dice qué va a pasar"/>
  </picture>
</p>

## Qué muestra

- **La dirección**, con el dominio del sitio destacado, ya desenvuelta si venía dentro de un SafeLink. Si el destino solo se conoce al abrirlo, dice *Enlace envuelto: el destino real se conocerá al abrirlo*.
- **De dónde vino**: *Desde Slack*, *Desde Outlook*… La aplicación que estaba al frente cuando hiciste clic.
- **Tus navegadores y sus perfiles**, cada uno con su tecla. Los nombres son cortos: *Google Chrome* se muestra como *Chrome*, y puedes escribir otro en la pantalla del navegador.
- **Qué va a pasar**, al pie: *Solo esta vez, en Chrome*, por ejemplo. Cambia a medida que te mueves.

## Abrir el enlace

| Acción | Qué hace |
| :-- | :-- |
| Clic en un navegador o un perfil, o su **tecla** | Abre el enlace ahí |
| **`Enter`** | Abre el destino marcado. El primero está marcado desde el inicio |
| **`↑`** **`↓`** | Recorren los destinos. En TaBear y Mosaico saltan de una fila de tarjetas a la siguiente |
| **`Inicio`** y **`Fin`** | Van al primer destino y al último |
| **`←`** **`→`** | En TaBear, Mosaico y Compacto recorren los destinos, perfiles incluidos; en los demás estilos cambian el alcance |
| **`Tab`** y **`Shift+Tab`** | Cambian el alcance, en todos los estilos |
| Mantener **`Shift`** al elegir | Lo abre en una **ventana privada** |
| **`Ctrl+P`** (`⌘P` en Mac), o el botón **Abrir en privado** | Fija la ventana privada, para no tener que mantener Shift |
| **`Ctrl+C`** (`⌘C`), o *Copiar la dirección* | Copia el enlace y no abre nada |
| **`Esc`**, o clic fuera | Cierra la lista de un «+N» o el menú **Más** si están abiertos; si no, cierra el selector sin abrir nada |

El ratón y las flechas marcan el mismo destino: donde uno lo deja, sigue el otro. Apunta a los botones de arriba (abrir en privado, copiar, cerrar) y cada uno dice su tecla.

### Las teclas

Cada destino tiene su tecla: primero `1`–`9`, luego `Q W E R T Y`, `A S D F G H` y `Z X C V B N`. Las teclas siguen el orden de **Ajustes › Navegadores**, y cada perfil puede tener la suya propia en la pantalla de su navegador. La tecla de un perfil es la misma en todos los estilos, agrupado o no.

Un navegador sin modo privado (o uno personalizado sin su *argumento de ventana privada*) no puede abrirse en privado; TaBear no adivina el argumento, porque uno equivocado hace que algunos navegadores abran una página de error. En privado, las flechas se saltan esos navegadores, y elegir uno no abre nada: al pie dice *… no abre ventanas privadas: elige otro*.

## Recordar la elección: los alcances

Al pie del selector hay una fila de **alcances**. El que está seleccionado decide qué pasa *después* de abrir el enlace:

| Alcance | Recuerda | Ejemplo |
| :-- | :-- | :-- |
| **Solo esta vez** (por defecto) | Nada | — |
| **Esta URL** | Esta dirección exacta, con su consulta | `https://docs.google.com/document/d/abc` |
| **Subdominio** | Todos los enlaces de este host | `docs.google.com` |
| **Todo el sitio** | El sitio y todos sus subdominios | `google.com`, que cubre `mail.`, `drive.`, `docs.`… |
| **Empieza con**, **Termina con** o **Contiene** | Las direcciones con ese trozo, tomado del enlace | Todo lo que empieza con `github.com/mi-equipo` |
| **Desde Slack** (el nombre de la app) | Todo lo que envía esa aplicación, sea cual sea la dirección | Todo lo de Slack |

La fila muestra *Solo esta vez*, *Todo el sitio*, *Esta URL* y *Subdominio*; **Más** guarda los demás. Los que no tienen sentido para ese enlace no se pueden elegir. Muévete entre alcances con **`Tab`** y **`Shift+Tab`**, o haz clic en ellos, y *después* elige el navegador. La frase de encima te dice lo que vas a hacer: *Solo esta vez, en Chrome*, *Todo google.com se abrirá siempre en Chrome*…

Si además tenías activada la ventana privada, la regla abre en privado cada vez.

> **Cuidado con *Esta URL*.** Guarda la dirección completa. Si el enlace lleva una sesión o un token para restablecer una contraseña, elige el subdominio o el sitio.

Cómo compiten las reglas y cómo cambiarlas después está en [[Reglas]].

## Perfiles agrupados y «+N»

Con **Agrupados**, en **Ajustes › Navegadores**, cada navegador ocupa un solo lugar: al elegirlo abre su perfil predeterminado, y los demás perfiles aparecen a su lado, cada uno con su tecla. Cuando no caben todos, el último lugar dice **«+N»** (*+3 perfiles más*): haz clic en él para ver el resto, o llega con las flechas y aparecen. Con **Por separado**, cada perfil ocupa su propio lugar.

Teclas y Compacto siempre muestran cada perfil por separado, porque en ellos cada perfil es una tecla o un ícono propio. Un navegador con un solo perfil muestra solo su nombre.

## Seis estilos

En **Ajustes › Apariencia › Estilo**:

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-look-es-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-look-es-light.png" alt="Ajustes › Apariencia: la vista previa del selector con tus navegadores y los seis estilos para elegir"/>
  </picture>
</p>

| Estilo | Para qué | Cómo se ve |
| :-- | :-- | :-- |
| **TaBear** (el predeterminado) | Tarjetas y oso | TaBear se asoma sobre el selector, mira el navegador que apuntas y se pone antifaz en privado. Tarjetas de a tres por fila |
| **Clásico** | Lista | Una fila por destino, con el perfil bajo el nombre. Muestra nueve filas y el resto se desplaza por debajo |
| **Mosaico** | Cuadrícula | Una hoja de tarjetas que muestra todos los perfiles de un vistazo. Útil cuando tienes muchos |
| **Compacto** | Solo íconos | Los íconos en fila, con el perfil en una insignia y TaBear asomado detrás; `←` `→` los recorren |
| **Teclas** | Para el teclado | Una fila por destino con su tecla grande delante; abajo dice qué hace cada tecla |
| **Texto** | Sin íconos | Una línea por navegador, su nombre en negrita y sus perfiles como palabras con su tecla |

Todos responden a las mismas teclas.

La página dibuja cada estilo con tus propios navegadores apenas lo eliges. **Probar el selector**, arriba, muestra el de verdad con un enlace de ejemplo; no abre nada. Con uno o dos navegadores, en los estilos con tarjetas, los huecos te invitan a agregar otro navegador o un perfil.

En la misma página eliges el **tema**, el **contraste alto** (texto más marcado, bordes visibles y el selector siempre opaco), el **tamaño del texto**, la **fuente**, la **densidad** de las filas o tarjetas y **dónde aparece** el selector. Consulta [[Ajustes|Ajustes#apariencia]].

El selector usa el material del sistema: **Acrylic** en Windows 11, **Liquid Glass** en macOS 26 o posterior y **vibrancy** en macOS anteriores. En Windows 10, en Linux, con *Reducir transparencia* o con contraste alto, se ve sólido.

## Actualizaciones en el selector

Cuando hay una versión nueva, aparece una franja arriba del selector: *Versión 2.x lista*, con **Actualizar** y **Ahora no**. Con el teclado, **`↑`** desde la primera línea de destinos llega a ella, **`←`** **`→`** recorren sus botones, **`Enter`** presiona uno y **`↓`** vuelve. Al presionar Actualizar se instala y TaBear se reinicia solo. Más en [[Actualizaciones]].

## Cuando algo falla

Si un navegador no arranca, se borró un perfil o una regla no se puede guardar, el selector o el aviso lo dicen en palabras simples (*El navegador no arrancó*, *El perfil Trabajo ya no existe*…) y el error queda escrito en el registro local, sin datos personales. Consulta [[Solución de problemas|Solución-de-problemas]].
