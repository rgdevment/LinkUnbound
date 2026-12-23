# Cómo ayudar

TaBear lo hace una sola persona en su tiempo libre. Toda ayuda cuenta, y casi ninguna necesita código.

## Úsalo y cuéntanos

- **Informa un error**: [abre un reporte](https://github.com/rgdevment/LinkUnbound/issues/new). Adjuntar un [informe de diagnóstico](Solución-de-problemas#armar-un-informe) ahorra muchas idas y vueltas.
- **Un navegador que no detecta**, o un argumento de ventana privada que no conoce: di cuál, con su versión y tu sistema.
- **Ideas**: lo que te gustaría que hiciera un selector de navegador. [Propón una idea](https://github.com/rgdevment/LinkUnbound/issues/new?template=idea.yml), o [haz una pregunta](https://github.com/rgdevment/LinkUnbound/issues/new?template=question.yml) cuando algo no quede claro.
- **Problemas de seguridad**: en privado, como explica [SECURITY.md](https://github.com/rgdevment/LinkUnbound/blob/main/SECURITY.md), nunca en un reporte público.

## Corre la voz

No hay telemetría ni publicidad, así que la gente solo encuentra TaBear cuando alguien lo recomienda. Una estrella en [GitHub](https://github.com/rgdevment/LinkUnbound), una valoración en [Microsoft Store](https://apps.microsoft.com/detail/9N9F7C8Q43KC) o mencionárselo a un colega que hace malabares con navegadores, todo ayuda.

## Apoya el trabajo

TaBear es gratuito y lo seguirá siendo. Si te ahorra un fastidio al día:

- [Patrocinar en GitHub](https://github.com/sponsors/rgdevment)
- [Invítame un café](https://buymeacoffee.com/rgdevment)

Si no puedes o no quieres, no pasa nada.

## Traduce

No hace falta programar. Un idioma es una carpeta, `locales/<código>/`, que copia `locales/en/`; traduces los textos de dentro y la envías desde la web de GitHub. Lo que dejes sin traducir sale en el idioma base o en inglés. El paso a paso está en [[Traducir]].

## Programa

TaBear es un workspace de Cargo (Rust) más una ventana de ajustes en React sobre Tauri:

| Carpeta | Qué contiene |
| :-- | :-- |
| `crates/linkunbound-core` | Rust puro: URL, reglas, navegadores, preferencias, el canal de versiones. Sin API de plataforma |
| `crates/linkunbound-platform` | Lo que el resto le pide a cualquier sistema: carpetas, abrir programas, archivos locales |
| `crates/linkunbound-win` | Windows: registro, detección, íconos, inicio |
| `crates/linkunbound-mac` | macOS: Launch Services, Apple Events, íconos, ítem de inicio |
| `crates/linkunbound-linux` | Linux: entradas de escritorio, portales, Wayland y X11, bandeja |
| `crates/linkunbound-shell` | El residente: el selector y el aviso en Slint, la bandeja, instancia única |
| `app/` | La ventana de ajustes (React) y su lado Tauri |

Para empezar:

```sh
git clone https://github.com/rgdevment/LinkUnbound.git
cd LinkUnbound
pnpm install && pnpm --dir app install
bash scripts/sidecar.sh
cd app && pnpm run tauri dev
```

Todo pull request parte de un issue abierto: [abre uno](https://github.com/rgdevment/LinkUnbound/issues/new/choose) o elige uno, y escribe `Refs #123` en la descripción con su número. Antes de abrirlo:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace    # cargo install cargo-nextest --locked
bash scripts/rules.sh
pnpm --dir app run lint && pnpm --dir app test
```

Crea tu rama desde el último `main`, con la forma `tipo/qué`. Los commits siguen Conventional Commits. El primer pull request te pide firmar una única vez un [CLA](https://github.com/rgdevment/LinkUnbound/blob/main/CLA.md); conservas los derechos de autor de tu trabajo.

Todo lo demás (lo que necesita cada sistema, la arquitectura, las convenciones, los hooks) está en [CONTRIBUTING.md](https://github.com/rgdevment/LinkUnbound/blob/main/CONTRIBUTING.md), en inglés.

## Mejora este wiki

¿Encontraste algo incorrecto, confuso o que falta aquí? Abre un reporte en el repositorio principal e indica qué página.
