# Instalación

## Requisitos

- **Windows 10 u 11**, o **macOS 13 (Ventura)** o posterior.
- Al menos dos navegadores instalados. Con uno solo no hay nada que elegir.

## Windows

### Microsoft Store (recomendado)

[Descarga tabear desde Microsoft Store](https://apps.microsoft.com/detail/9N9F7C8Q43KC). Un clic, sin advertencias de seguridad, y la Store lo mantiene actualizado.

### winget

```powershell
winget install rgdevment.LinkUnbound
```

El administrador de paquetes de Windows toma el mismo instalador de GitHub Releases, lo compara con el hash de su catálogo y lo instala para tu usuario. Desde ahí tabear se mantiene actualizado solo, así que `winget upgrade --all` no lo toca; `winget upgrade rgdevment.LinkUnbound` sigue funcionando cuando lo nombras.

### Instalador independiente

Descarga el `.exe` desde [GitHub Releases](https://github.com/rgdevment/LinkUnbound/releases/latest) y ejecútalo. El instalador:

1. registra tabear como un navegador que Windows puede ofrecer,
2. lo inicia, así que ya queda en la bandeja del sistema,
3. ofrece quitar LinkUnbound 1.x si lo encuentra (consulta [[Si vienes de la 1.x|Si-vienes-de-la-1.x]]).

**Advertencias de seguridad.** tabear es un proyecto independiente y el instalador está firmado con un certificado autofirmado. Por eso:

- Chrome o Edge pueden retener la descarga: elige **Conservar** o **Conservar de todos modos**.
- SmartScreen puede decir *Windows protegió tu PC*: elige **Más información › Ejecutar de todas formas**. Solo pasa una vez.

Un certificado de firma de código de confianza cuesta entre 200 y 800 dólares al año. El código es completamente abierto, así que puedes leer cada línea. Si prefieres no ver ninguna advertencia, usa Microsoft Store.

## macOS

### Homebrew (recomendado)

```bash
brew tap rgdevment/tap
brew trust rgdevment/tap
brew install --cask tabear
```

La aplicación está firmada y notarizada por Apple. Homebrew elige por sí solo la versión para tu chip. Si ya tenías instalado el cask `linkunbound`, Homebrew lo migra a `tabear` automáticamente.

Para probar las versiones preliminares:

```bash
brew install --cask tabear-beta
```

### Imagen de disco

Descarga el `.dmg` desde [GitHub Releases](https://github.com/rgdevment/LinkUnbound/releases/latest). Hay dos:

| Archivo | Para |
| :-- | :-- |
| `…aarch64.dmg` | Apple Silicon (M1, M2, M3, M4…) |
| `…x86_64.dmg` | Mac con Intel |

Menú Apple › **Acerca de esta Mac** te dice qué chip tiene la tuya.

Abre la imagen y **arrastra tabear a Aplicaciones**. Luego ábrelo desde Aplicaciones, no desde la imagen de disco: una copia que se ejecuta desde la imagen no puede ser navegador predeterminado, porque la ruta que registraría desaparece al expulsar la imagen. Los ajustes te avisan si lo intentas.

## Después de instalar

Sigue con [[Primeros pasos|Primeros-pasos]]: tabear no hace nada hasta que es el navegador predeterminado.

## Desinstalar

**Windows:** Configuración › Aplicaciones › tabear › Desinstalar (o el desinstalador independiente, o `winget uninstall rgdevment.LinkUnbound`). Tus reglas y navegadores se conservan, salvo que también borres `%LOCALAPPDATA%\LinkUnbound\`.

**macOS:** arrastra `tabear.app` a la papelera, o `brew uninstall --cask tabear` (Homebrew migra el cask anterior `linkunbound` automáticamente). Para no dejar nada, borra también `~/Library/Application Support/LinkUnbound/`.

Antes de desinstalar conviene usar **Ajustes › Mantenimiento › Quitar tabear de Windows** (o *Dejar de ser el navegador predeterminado* en Mac), para que los enlaces vuelvan limpiamente a otro navegador. Más en [[Privacidad|Privacidad#borrarlo-todo]].
