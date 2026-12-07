# Vendored crates

Third-party crates kept here with a change tabear needs and upstream does not have yet.
They are not workspace members (`exclude = ["vendor"]`), so fmt, clippy, tests, the line
ceiling and SonarCloud leave them alone. They reach the build only through `[patch.crates-io]`
in the root `Cargo.toml`.

## softbuffer 0.4.8

**Why (Wayland):** softbuffer creates its Wayland buffers as `Xrgb8888`, so the compositor
ignores the alpha Slint wrote and the room around the picker's sheet, left for its shadow,
shows as a black frame.

**Why (macOS):** on macOS, softbuffer hands every frame to Core Graphics as
`CGImageAlphaInfo::NoneSkipFirst`, which reads the alpha byte as padding: every pixel lands
opaque. Slint's software renderer does write premultiplied alpha into that byte, so with it
dropped nothing behind the picker's view can show through, and the Liquid Glass or vibrancy
view under it stays hidden.

**What changed:** each marked `LinkUnbound:`. One line in `src/backends/cg.rs`, from
`NoneSkipFirst` to `PremultipliedFirst`, and the two buffer formats in
`src/backends/wayland/buffer.rs`, from `Xrgb8888` to `Argb8888`. Everything else is the crate as published on
crates.io (`.cargo_vcs_info.json` names the upstream commit), minus the files only its own
CI used. Windows, X11 and the other backends are untouched.

**Licence:** MIT OR Apache-2.0, both texts beside it. It was already listed in the
third-party notices as a dependency of Slint.

**When it goes:** once a released softbuffer keeps the alpha on both and Slint depends on
it. Then delete `vendor/softbuffer` and the `[patch.crates-io]` entry, and check that
`cargo run -p linkunbound-shell --example preview -- --glass` on a Mac still shows the
desktop blurred behind the picker, and that on Wayland the picker has no black frame.

**Updating Slint meanwhile:** if Slint moves to a softbuffer other than 0.4.8, the patch
stops applying and Cargo warns that it is unused. Copy the new version here, carry the
same lines over, and update this note.

## i-slint-backend-winit 1.18.1

**Why:** two things in Slint's winit backend keep tabear's picker from taking the front on
Linux. On Wayland, every window adapter registers itself to be created as soon as the event
loop runs, shown or not, so the picker's `xdg_toplevel` is made at startup without a buffer;
when the first link maps it, the compositor never hands it the keyboard. And the window
attributes hook runs only once, when the adapter is made: every later window, such as the
one Wayland makes anew each time the picker comes back, loses tabear's app id and the
activation token its link arrived with.

**What changed:** each change is marked `LinkUnbound:`.

- `winitwindowadapter.rs`, `WinitWindowAdapter::new`: on Wayland the adapter is not
  registered as inactive; its window is made on the first `show()`, as on every later one.
- `lib.rs` and `winitwindowadapter.rs`: the hook moves from `Backend` to the adapter (a
  shared `Rc` instead of a `Box`) and runs in `ensure_window`, on every window made, instead
  of in `create_window_adapter`.

Everything else is the crate as published on crates.io (`.cargo_vcs_info.json` names the
upstream commit), minus its `Cargo.lock`.

**Changed on:** 2026-12-07, both changes above.

**Licence:** the copy and the patch on it are distributed under the expression the files
already carry, `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`,
copyright SixtyFPS GmbH. The three texts are in `LICENSES/`, and every file keeps its copyright
line and SPDX header untouched; the changed lines are only the ones marked `LinkUnbound:`, in
`lib.rs` and `winitwindowadapter.rs`. It was already listed in the third-party notices as part
of Slint.

**When it goes:** once a released Slint makes Wayland windows on their first `show()` and
runs the hook on every window it makes. Then delete `vendor/i-slint-backend-winit` and its
`[patch.crates-io]` entry, and check on a Wayland session that the first link of a session
opens the picker with the keyboard, and that the browser chosen from it comes to the front.

**Updating Slint meanwhile:** the patch only applies while Slint asks for
`i-slint-backend-winit` 1.18.1. On a newer Slint, Cargo warns that it is unused: copy the new
version here, carry the `LinkUnbound:` changes over, and update this note.
