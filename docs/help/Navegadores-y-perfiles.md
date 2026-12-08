# Navegadores y perfiles

## Qué detecta tabear

Al iniciar, tabear le pregunta al sistema qué navegadores hay instalados: el registro en Windows, Launch Services en Mac. Cualquier navegador que el sistema conozca aparece, con su ícono. No hay que configurar nada.

![La página Navegadores: Chrome, Firefox y Vivaldi detectados con sus perfiles, y el formulario para agregar uno a mano](https://raw.githubusercontent.com/rgdevment/LinkUnbound/main/resources/assets/store/screenshots/es/04-navegadores.png)

En los **navegadores basados en Chromium** (Chrome, Edge, Brave, Vivaldi, Opera, Arc, Chromium y otros) también lee sus **perfiles**, con los nombres que les diste, y cada perfil se convierte en su propia fila del selector. Cada canal lee sus propios perfiles, así que Chrome Beta no ofrece los de Chrome.

Firefox y sus parientes aparecen como una sola fila que abre en el perfil que Firefox elija. Si quieres una fila por cada perfil de Firefox, agrega un navegador personalizado (más abajo) con `-P "Nombre del perfil"` como argumento.

## Ventanas privadas

tabear conoce el argumento de ventana privada que espera cada familia:

| Familia | Argumento |
| :-- | :-- |
| Microsoft Edge | `-inprivate` |
| Firefox, LibreWolf, Waterfox, Zen | `-private-window` |
| Opera | `--private` |
| Chrome, Chromium, Brave, Vivaldi, Thorium, ungoogled-chromium, Arc | `--incognito` |

Un navegador que no reconoce se queda **sin** ventana privada en vez de recibir un argumento adivinado: uno equivocado no se ignora (Chromium lo lee como una dirección y Firefox abre una página de error). A un navegador personalizado puedes darle su propio argumento.

**Ajustes › Navegadores** indica junto a cada uno si *admite ventana privada*.

## Ajustes › Navegadores

La página tiene dos grupos: **Detectados en el equipo** y **Agregados por ti**. Con cada navegador puedes:

- **Subirlo o bajarlo**: el orden es el del selector, y las teclas `1`–`9` lo siguen.
- **Ocultarlo** del selector sin borrarlo. Un navegador (o un perfil) que nunca usas para enlaces deja de ocupar una tecla.
- **Duplicarlo**, para tener el mismo navegador dos veces con argumentos distintos. Por ejemplo, Chrome con `--new-window`, o un perfil de Firefox con `-P Trabajo`.
- **Editarlo**: nombre, argumentos, argumento de ventana privada e ícono. La ruta del ejecutable de un navegador detectado le pertenece a la detección; un nuevo escaneo la restauraría.
- **Eliminarlo**, solo si lo agregaste tú. Las reglas que apuntaban a él quedan sin destino y volverán a preguntarte.

## Agregar un navegador a mano

**Agregar un navegador** pide:

| Campo | Qué poner |
| :-- | :-- |
| **Nombre** | Cómo aparece en el selector |
| **Ruta del ejecutable** (Windows) / **Ruta de la aplicación (.app)** (Mac) | El programa a iniciar, por ejemplo `C:\Tools\MiNavegador\browser.exe` o `/Applications/MiNavegador.app` |
| **Argumentos adicionales** | Lo que se agrega antes del enlace. Pon entre comillas los argumentos que lleven espacios |
| **Argumento de ventana privada** | `--incognito`, `-private-window`… Sin él, ese navegador no puede abrir en privado desde el selector |
| **Ruta de ícono personalizado** | Opcional, un archivo de imagen |

Útil para navegadores portables, versiones de desarrollo, un segundo perfil de Firefox o un navegador que el sistema no registra.

## ¿Instalaste un navegador nuevo?

**Ajustes › Navegadores › Volver a buscar navegadores** (*Buscar*) vuelve a leer el sistema y dice cuántos son nuevos y cuántos ya no están. Los navegadores detectados que habías ocultado vuelven a aparecer; se conservan los nombres, argumentos, íconos y el orden que les diste, y también los navegadores que agregaste a mano.

## Si desaparece un perfil

Si borras un perfil de Chromium al que apunta una regla, el siguiente enlace de esa regla dice *El perfil … ya no existe* y te deja elegir otro navegador. Cambia o elimina la regla en **Ajustes › Reglas**.
