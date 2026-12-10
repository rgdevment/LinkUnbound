# El selector

El selector es la ventanita que aparece cuando un enlace no tiene [[regla|Reglas]]: junto al puntero, o al centro de la pantalla si lo prefieres (en Wayland, donde lo ubique tu escritorio). Está pensado para responderse con una tecla y luego quitarse del camino.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/picker-tabear-es-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/picker-tabear-es-light.png" alt="El selector en el estilo Tabear, con los perfiles de Chrome y Firefox agrupados bajo su navegador"/>
  </picture>
</p>

## Qué muestra

- **La dirección**, ya desenvuelta si venía dentro de un SafeLink. Si el destino solo se conoce al abrirlo, dice *Enlace envuelto: el destino real se conocerá al abrirlo*.
- **De dónde vino**: *Desde Slack*, *Desde Outlook*… La aplicación que estaba al frente cuando hiciste clic.
- **Tus navegadores y sus perfiles**, cada uno con su tecla. Con nombres cortos, *Google Chrome* se muestra como *Chrome* y el perfil va debajo.

## Abrir el enlace

| Acción | Qué hace |
| :-- | :-- |
| Clic en un navegador o un perfil, o su **tecla** | Abre el enlace ahí |
| **`↑`** **`↓`**, y luego **`Enter`** | Recorre los destinos y abre el elegido. En Tabear y Mosaico saltan de una fila de tarjetas a la siguiente |
| **`←`** **`→`** | En Tabear, Mosaico y Compacto recorren los destinos, perfiles incluidos; en los demás estilos cambian el alcance |
| Mantener **`Shift`** al elegir | Lo abre en una **ventana privada** |
| **`Ctrl+P`** (`⌘P` en Mac), o la píldora **Privada** | Fija la ventana privada, para no tener que mantener Shift |
| **`Ctrl+C`** (`⌘C`), o *Copiar la dirección* | Copia el enlace y no abre nada |
| **`Esc`**, o clic fuera | Cierra la lista de un «+N» si está abierta; si no, cierra el selector sin abrir nada |

### Las teclas

Cada destino tiene su tecla: primero `1`–`9`, luego `Q W E R T Y`, `A S D F G H` y `Z X C V B N`. Las teclas siguen el orden de **Ajustes › Navegadores**, y cada perfil puede tener la suya propia en la pantalla de su navegador. La tecla de un perfil es la misma en todos los estilos, agrupado o no.

Un navegador sin modo privado (o uno personalizado sin su *argumento de ventana privada*) no puede abrirse en privado; tabear no adivina el argumento, porque uno equivocado hace que algunos navegadores abran una página de error.

## Recordar la elección: los alcances

Sobre los navegadores hay una fila de **alcances**. El que está seleccionado decide qué pasa *después* de abrir el enlace:

| Alcance | Recuerda | Ejemplo |
| :-- | :-- | :-- |
| **Solo esta vez** (por defecto) | Nada | — |
| **Esta URL** | Esta dirección exacta, con su consulta | `https://docs.google.com/document/d/abc` |
| **Subdominio** | Todos los enlaces de este host | `docs.google.com` |
| **Todo el sitio** | El sitio y todos sus subdominios | `google.com`, que cubre `mail.`, `drive.`, `docs.`… |
| **Desde Slack** (el nombre de la app) | Todo lo que envía esa aplicación, sea cual sea la dirección | Todo lo de Slack |

La fila muestra *Solo esta vez*, *Todo el sitio*, *Esta URL* y *Subdominio*; **Más** guarda el de la aplicación de donde vino el enlace. Muévete entre alcances con **`Tab`** y **`Shift+Tab`** (o con **`←`** **`→`** donde no recorren los destinos), o haz clic en ellos, y *después* elige el navegador. La etiqueta cambia para decirte lo que vas a hacer: *Recordar todo el sitio*, *Recordar desde Slack*…

Si además tenías **Privada** activada, la regla abre en privado cada vez.

> **Cuidado con *Esta URL*.** Guarda la dirección completa. Si el enlace lleva una sesión o un token para restablecer una contraseña, elige el subdominio o el sitio.

Cómo compiten las reglas y cómo cambiarlas después está en [[Reglas]].

## Perfiles agrupados y «+N»

Con **Ajustes › Navegadores › Perfiles de un mismo navegador › Agrupados**, cada navegador ocupa un solo lugar: al elegirlo abre su perfil predeterminado, y los demás perfiles aparecen a su lado, cada uno con su tecla. Cuando no caben todos, el último lugar dice **«+N»** (*+3 perfiles más*): haz clic en él para ver el resto. Con **Por separado**, cada perfil ocupa su propio lugar.

Teclas y Compacto siempre muestran cada perfil por separado, porque en ellos cada perfil es una tecla o un ícono propio. Un navegador con un solo perfil muestra solo su nombre.

## Seis estilos

En **Ajustes › Apariencia › Selector › Estilo**:

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-look-es-dark.png"/>
    <img src="https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/screenshots/settings-look-es-light.png" alt="Ajustes › Apariencia: los seis estilos del selector en tres columnas por dos filas"/>
  </picture>
</p>

| Estilo | Para qué | Cómo se ve |
| :-- | :-- | :-- |
| **Tabear** (el predeterminado) | Tarjetas y oso | tabear se asoma sobre el selector, mira el navegador que apuntas y se pone antifaz en privado. Tarjetas de a tres por fila |
| **Clásico** | Lista | Una fila por destino, con el perfil bajo el nombre. Muestra nueve filas y el resto se desplaza por debajo |
| **Mosaico** | Cuadrícula | Una hoja de tarjetas que muestra todos los perfiles de un vistazo. Útil cuando tienes muchos |
| **Compacto** | Solo íconos | Los íconos en fila, con el perfil en una insignia y tabear asomado detrás; `←` `→` los recorren |
| **Teclas** | Para el teclado | Una fila por destino con su tecla grande delante; abajo dice qué hace cada tecla |
| **Texto** | Sin íconos | Una línea por navegador, su nombre en negrita y sus perfiles como palabras con su tecla |

Todos responden a las mismas teclas.

**Vista previa**, junto a los estilos, muestra el selector con un enlace de ejemplo para que pruebes un estilo antes de quedártelo; no abre nada. Con uno o dos navegadores, los huecos te invitan a agregar otro navegador o un perfil.

En la misma página eliges el **tema**, el **contraste alto** (texto más marcado, bordes visibles y el selector siempre opaco), el **tamaño del texto**, la **fuente**, la **densidad** de las filas o tarjetas y **dónde aparece** el selector. Consulta [[Ajustes|Ajustes#apariencia]].

El selector usa el material del sistema: **Acrylic** en Windows 11, **Liquid Glass** en macOS 26 o posterior y **vibrancy** en macOS anteriores. En Windows 10, en Linux, con *Reducir transparencia* o con contraste alto, se ve sólido.

## Actualizaciones en el selector

Cuando hay una versión nueva, aparece una franja arriba del selector: *Versión 2.x lista*, con **Actualizar** y **Ahora no**. Al presionar Actualizar se instala y tabear se reinicia solo. Más en [[Actualizaciones]].

## Cuando algo falla

Si un navegador no arranca, se borró un perfil o una regla no se puede guardar, el selector o el aviso lo dicen en palabras simples (*El navegador no arrancó*, *El perfil Trabajo ya no existe*…) y el error queda escrito en el registro local, sin datos personales. Consulta [[Solución de problemas|Solución-de-problemas]].
