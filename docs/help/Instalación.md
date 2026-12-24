# Instalación

## Requisitos

- **Windows 10 u 11**, **macOS 13 (Ventura)** o posterior, o **Linux** con GNOME o KDE Plasma (mira [Linux](#linux-beta)).
- Al menos dos navegadores instalados. Con uno solo no hay nada que elegir.

## Windows

### Microsoft Store (recomendado)

[Descarga TaBear desde Microsoft Store](https://apps.microsoft.com/detail/9N9F7C8Q43KC). Un clic, sin advertencias de seguridad, y la Store lo mantiene actualizado.

### winget

```powershell
winget install tabear
```

El administrador de paquetes de Windows toma el mismo instalador de GitHub Releases, lo compara con el hash de su catálogo y lo instala para tu usuario. Desde ahí TaBear se mantiene actualizado solo, así que `winget upgrade --all` no lo toca; `winget upgrade rgdevment.LinkUnbound` sigue funcionando cuando lo nombras.

### Instalador independiente

Descarga el `.exe` desde [GitHub Releases](https://github.com/rgment-dev/LinkUnbound/releases/latest) y ejecútalo. El instalador:

1. registra TaBear como un navegador que Windows puede ofrecer,
2. lo inicia, así que ya queda en la bandeja del sistema,
3. ofrece quitar LinkUnbound 1.x si lo encuentra (consulta [[Si vienes de la 1.x|Si-vienes-de-la-1.x]]).

**Advertencias de seguridad.** TaBear es un proyecto independiente y el instalador está firmado con un certificado autofirmado. Por eso:

- Chrome o Edge pueden retener la descarga: elige **Conservar** o **Conservar de todos modos**.
- SmartScreen puede decir *Windows protegió tu PC*: elige **Más información › Ejecutar de todas formas**. Solo pasa una vez.

Un certificado de firma de código de confianza cuesta entre 200 y 800 dólares al año. El código es completamente abierto, así que puedes leer cada línea. Si prefieres no ver ninguna advertencia, usa Microsoft Store.

## macOS

### Homebrew (recomendado)

```bash
brew tap rgment-dev/tap
brew trust rgment-dev/tap
brew install --cask rgment-dev/tap/tabear
```

La aplicación está firmada y notarizada por Apple. Homebrew elige por sí solo la versión para tu chip. Si ya tenías instalado el cask `linkunbound`, Homebrew lo migra a `tabear` automáticamente.

Si agregaste el tap cuando se llamaba `rgdevment/tap`, el siguiente `brew update` le cambia el nombre a `rgment-dev/tap` y deja de confiar en él. Ejecuta una vez `brew trust rgment-dev/tap` para que Homebrew siga actualizando TaBear. Las actualizaciones desde la propia aplicación no dependen de esto.

Para probar las versiones preliminares:

```bash
brew install --cask rgment-dev/tap/tabear-beta
```

### Imagen de disco

Descarga el `.dmg` desde [GitHub Releases](https://github.com/rgment-dev/LinkUnbound/releases/latest). Hay dos:

| Archivo | Para |
| :-- | :-- |
| `…aarch64.dmg` | Apple Silicon (M1, M2, M3, M4…) |
| `…x86_64.dmg` | Mac con Intel |

Menú Apple › **Acerca de esta Mac** te dice qué chip tiene la tuya.

Abre la imagen y **arrastra TaBear a Aplicaciones**. Luego ábrelo desde Aplicaciones, no desde la imagen de disco: una copia que se ejecuta desde la imagen no puede ser navegador predeterminado, porque la ruta que registraría desaparece al expulsar la imagen. Los ajustes te avisan si lo intentas.

## Linux (beta)

### Paquete `.deb` o `.rpm`

Descarga el paquete de tu sistema y de tu máquina desde [GitHub Releases](https://github.com/rgment-dev/LinkUnbound/releases/latest):

| Archivo | Para |
| :-- | :-- |
| `…-linux-x86_64.deb` | Ubuntu y Debian en Intel o AMD |
| `…-linux-aarch64.deb` | Ubuntu y Debian en ARM |
| `…-linux-x86_64.rpm` | Fedora en Intel o AMD |
| `…-linux-aarch64.rpm` | Fedora en ARM |

`uname -m` en una terminal te dice cuál es la tuya. Luego instálalo desde la carpeta donde lo descargaste:

```bash
# Ubuntu, Debian
sudo apt install ./tabear-*-linux-x86_64.deb
# Fedora
sudo dnf install ./tabear-*-linux-x86_64.rpm
```

El gestor de paquetes trae lo que TaBear necesita, y TaBear aparece en tu lista de apps. Desde ahí se actualiza solo (mira [[Actualizaciones]]). No hay repositorio apt ni dnf, Flatpak ni Snap.

### Lo que necesita tu escritorio

- **GNOME o KDE Plasma**, en **Wayland o X11**.
- **WebKitGTK 4.1, versión 2.44 o más nueva**, que dibuja la ventana de ajustes: la traen Ubuntu 24.04 o más nuevo, Debian 13 y Fedora.
- **El atajo global** pasa en Wayland por el portal GlobalShortcuts de tu escritorio: GNOME 48 o más nuevo, y Plasma 6. GNOME 46 (Ubuntu 24.04) no lo tiene, así que ahí creas tú el atajo (mira [[Solución de problemas|Solución-de-problemas#linux]]). En X11 funciona sin preguntar.
- **El ícono de la bandeja** es un StatusNotifierItem. Plasma lo muestra; GNOME necesita la extensión AppIndicator, que Ubuntu trae activada. Sin ella TaBear funciona igual, y lo abres desde la lista de apps.
- **Driver de NVIDIA:** si la ventana de ajustes sale negra, abre TaBear con `LINKUNBOUND_SAFE_GRAPHICS=1` (mira [[Solución de problemas|Solución-de-problemas#linux]]).

Linux es nuevo y solo se ha probado en máquinas virtuales: Ubuntu 24.04 y 26.04, Debian 13 y Fedora con KDE Plasma, en GNOME y KDE con Wayland y X11. En hardware real y en otros escritorios todavía puede haber sorpresas, así que cuéntanos cómo te va: [informa un error](https://github.com/rgment-dev/LinkUnbound/issues/new?template=bug_report.yml) o [haz una pregunta](https://github.com/rgment-dev/LinkUnbound/issues/new?template=question.yml).

## Después de instalar

Sigue con [[Primeros pasos|Primeros-pasos]]: TaBear no hace nada hasta que es el navegador predeterminado.

## Desinstalar

**Windows:** Configuración › Aplicaciones › TaBear › Desinstalar (o el desinstalador independiente, o `winget uninstall rgdevment.LinkUnbound`). Tus reglas y navegadores se conservan, salvo que marques **Eliminar los datos de la aplicación** en el desinstalador.

**Linux:** `sudo apt remove tabear` o `sudo dnf remove tabear`. Tus reglas y navegadores se conservan, salvo que también borres `~/.local/share/LinkUnbound/`.

**macOS:** arrastra `tabear.app` a la papelera, o `brew uninstall --cask tabear` (Homebrew migra el cask anterior `linkunbound` automáticamente). Para no dejar nada, borra también `~/Library/Application Support/LinkUnbound/`.

Antes de desinstalar conviene usar **Ajustes › Mantenimiento › Quitar TaBear de Windows** (o *Dejar de ser el navegador predeterminado* en Mac y en Linux), para que los enlaces vuelvan limpiamente a otro navegador. Más en [[Privacidad|Privacidad#borrarlo-todo]].
