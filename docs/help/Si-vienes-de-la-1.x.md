# Si vienes de la 1.x

TaBear 2.0 es una reescritura de LinkUnbound 1.x: un selector nuevo, una ventana de ajustes nueva, reglas por aplicación y su propio formato para reglas y preferencias. No promete traer todo lo de LinkUnbound 1.x. Parte de lo que puede leer y deja el resto a un lado, para que siempre puedas volver.

## Windows

**Quita primero la 1.x.** Si las dos están instaladas, se pelean por el mismo registro. El instalador de la 2.0 ofrece quitar una 1.x independiente cuando la encuentra. Una 1.x instalada desde Microsoft Store hay que desinstalarla a mano (Configuración › Aplicaciones).

**Qué se trae.** De una 1.x independiente, TaBear copia tus reglas y navegadores de `%LOCALAPPDATA%\LinkUnbound\` a `%USERPROFILE%\.tabear\`, y deja la carpeta vieja como estaba. Antes de escribir su propio formato, guarda una copia de los originales como `rules.1x.json` y `browsers.1x.json`.

Una copia de la 1.x de la Store guardaba sus archivos dentro de su paquete, y esos no se leen: empezarás sin reglas.

**Volver a la 1.x.** Desinstala la 2.0 sin borrar sus datos y vuelve a instalar la 1.x: lee `%LOCALAPPDATA%\LinkUnbound\`. Si una 2.x anterior dejó ahí `rules.1x.json` y `browsers.1x.json`, cópialos antes sobre `rules.json` y `browsers.json`.

## macOS

La 2.0 tiene un identificador de paquete nuevo (`dev.rgdevment.linkunbound`; la 1.x era `com.rgdevment.linkunbound`), así que macOS las ve como **dos aplicaciones distintas**. No se lee nada de la 1.x.

1. Cierra la 1.x y quítala. Si la 2.0 nota que la 1.x sigue instalada, **Ajustes › Predeterminadas** ofrece **Quitar la versión anterior**, que la mueve a la papelera.
2. Abre los ajustes de la 2.0 y vuelve a establecer TaBear como navegador predeterminado (**Predeterminadas › Usar TaBear para todo**).
3. Si queda una entrada antigua en Ajustes del Sistema › General › Ítems de inicio, quítala.

Si instalaste el cask anterior con Homebrew (`linkunbound`), Homebrew lo migra a `tabear` automáticamente.

## Restos que puedes borrar

- `navigate.log` y `startup_crash.log` en la carpeta de datos: los escribía la 1.x y la 2.x nunca los lee.
- `%APPDATA%\LinkUnbound\` en Windows, de versiones muy antiguas.
- En Mac, `~/Library/Preferences/com.rgdevment.linkunbound.plist`.

## La línea 1.x

La 1.x terminó en la 1.4.x y ya no recibe arreglos, tampoco de seguridad. Todo llega a la 2.x.
