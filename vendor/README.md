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

**Why (KWin):** before drawing, softbuffer waited with a blocking dispatch until the compositor
released the back buffer. KWin keeps the buffers of a window another window covers, so a rule's
notice covered by a click froze the resident's event loop: no timer ran and no further link
opened.

**What changed:** each marked `LinkUnbound:`. One line in `src/backends/cg.rs`, from
`NoneSkipFirst` to `PremultipliedFirst`, and the two buffer formats in
`src/backends/wayland/buffer.rs`, from `Xrgb8888` to `Argb8888`. In
`src/backends/wayland/mod.rs`, `buffer_mut` no longer blocks: it dispatches what is already
read, and if the back buffer is still held it draws into one already released, or else a new
one, redrawn whole. The held ones are kept until released, eight at most, the oldest let go
first. Everything else is the crate as published on
crates.io (`.cargo_vcs_info.json` names the upstream commit), minus the files only its own
CI used. Windows, X11 and the other backends are untouched.

**Licence:** MIT OR Apache-2.0, both texts beside it. It was already listed in the
third-party notices as a dependency of Slint.

**When it goes:** once a released softbuffer keeps the alpha on both and Slint depends on
it, and no longer waits for a buffer the compositor holds. Then delete `vendor/softbuffer` and the `[patch.crates-io]` entry, and check that
`cargo run -p linkunbound-shell --example preview -- --glass` on a Mac still shows the
desktop blurred behind the picker, and that on Wayland the picker has no black frame.

**Updating Slint meanwhile:** if Slint moves to a softbuffer other than 0.4.8, the patch
stops applying and Cargo warns that it is unused. Copy the new version here, carry the
same lines over, and update this note.

## i-slint-backend-winit 1.18.1

**Why (Linux):** two things in Slint's winit backend keep tabear's picker from taking the
front. On Wayland, every window adapter registers itself to be created as soon as the event
loop runs, shown or not, so the picker's `xdg_toplevel` is made at startup without a buffer;
when the first link maps it, the compositor never hands it the keyboard. And the window
attributes hook runs only once, when the adapter is made: every later window, such as the
one Wayland makes anew each time the picker comes back, loses tabear's app id and the
activation token its link arrived with.

**Why (muda):** Slint 1.18 asks for muda 0.19 and Tauri 2.13 for 0.22. Each copy of muda
defines the same Objective-C class, and with two of them the macOS release does not link.

**Why (screen readers):** the picker keeps the keyboard on one scope and moves a selection among
its rows. Slint tells a reader that the scope has the focus, so nothing is said of the row the
arrows land on. `accessible-delegate-focus` names a child by its place, one level down, and the
rows hang deeper and at no fixed place. And on macOS the first tree a reader asks for comes empty
while the real one is made: VoiceOver calls the picker an empty window and stays at that.

**What changed:** each change is marked `LinkUnbound:`.

- `winitwindowadapter.rs`, `WinitWindowAdapter::new`: on Wayland the adapter is not
  registered as inactive; its window is made on the first `show()`, as on every later one.
- `lib.rs` and `winitwindowadapter.rs`: the hook moves from `Backend` to the adapter (a
  shared `Rc` instead of a `Box`) and runs in `ensure_window`, on every window made, instead
  of in `create_window_adapter`.
- `Cargo.toml` and `muda.rs`: muda goes from 0.19 to 0.22, with the calls its interface
  changed. They are the ones Slint made itself in 1.19 and, for the last step, in
  [slint-ui/slint#15347](https://github.com/slint-ui/slint/pull/15347).
- `accesskit.rs`, `NodeCollection::focus_node`: where the focused item names no delegate, the
  focus a reader is told of is the first item inside it with `accessible-item-selected`, if the
  tree sent holds a node for it.
- `winitwindowadapter.rs`, `with_access_kit_adapter_from_weak_window_adapter`: items a change
  brought in are made before the adapter is borrowed, so the selected one already has its node.
- `accesskit.rs`, `have_the_tree_ready`, with two helpers in `macos.rs` and its call in
  `winitwindowadapter.rs`, `set_visibility`: on macOS, with VoiceOver on, the real tree is made
  before the window shows, and made again each time it comes back.

Everything else is the crate as published on crates.io (`.cargo_vcs_info.json` names the
upstream commit), minus its `Cargo.lock`.

**Changed on:** 2026-12-07, the two for Linux; 2026-12-23, muda and the two for screen readers;
2026-12-24, the one for VoiceOver.

**Licence:** the copy and the patch on it are distributed under the expression the files
already carry, `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`,
copyright SixtyFPS GmbH. The three texts are in `LICENSES/`, and every file keeps its copyright
line and SPDX header untouched; the changed lines are only the ones marked `LinkUnbound:`, in
`accesskit.rs`, `lib.rs`, `macos.rs`, `winitwindowadapter.rs`, `muda.rs` and `Cargo.toml`. It was
already listed in the third-party notices as part of Slint.

**When it goes:** once a released Slint makes Wayland windows on their first `show()`, runs
the hook on every window it makes, lets the focused item hand a reader's focus to one at any
depth, gives VoiceOver no empty tree first, and uses the same `muda` as Tauri: `cargo tree -d
--target all` names no second one without this copy. The muda change alone goes with Slint
1.20. Then delete `vendor/i-slint-backend-winit` and its `[patch.crates-io]` entry, and check
on a Wayland session that the first link of a session opens the picker with the keyboard, and
that the browser chosen from it comes to the front. With a screen reader on, check that the
arrows read out each destination.

**Updating Slint meanwhile:** the patch only applies while Slint asks for
`i-slint-backend-winit` 1.18.1. On a newer Slint, Cargo warns that it is unused: copy the new
version here, carry the `LinkUnbound:` changes over, and update this note.

## winit 0.30.13

**Why:** on Wayland, the browser chosen in the picker stayed behind the window in front when
it was already running. The token tabear hands it was asked by winit with `set_surface` alone,
and both compositors refuse such a token: KWin stores it with serial 0, and `mayActivate` wants
one no older than the last key, click or touch; Mutter's `token_can_activate` wants a seat and
a serial that is the keyboard enter, a key held, the last key let go, or a press on that
surface. winit keeps no serial of the keyboard at all, and asks for a token only through an
event that arrives after the picker has already launched and hidden.

**Why (Windows):** winit shows every window with `SW_SHOW`, which activates it even when it
wears `WS_EX_NOACTIVATE`, so the notice of a rule took the keyboard from whatever was being typed.

**What changed:** each change is marked `LinkUnbound:`.

- `windows/window_state.rs`, `apply_diff`: a window that wears `WS_EX_NOACTIVATE` is shown with
  `SW_SHOWNOACTIVATE`.
- `wayland/window/state.rs`: `WindowState` keeps the serial and seat of the latest keyboard
  enter, key, button press or touch down on the window (`note_input`, `latest_input`), and
  apart, those of the keyboard enter that gave it the focus (`note_focus`, `focus_input`).
- `wayland/seat/keyboard/mod.rs`, `seat/pointer/mod.rs` and `seat/touch/mod.rs`: those
  events write it.
- `wayland/window/mod.rs`: `request_activation_token` adds `set_serial` when there is one,
  and the new `activation_token_now` asks for a token on a queue of its own and waits one
  roundtrip for it, so the token is in hand inside the event that chose.
  `activation_token_for_the_focus_now` does the same naming the keyboard enter, which Mutter
  honours for as long as the window keeps the focus, after a click as after a key.
- `platform_impl/linux/mod.rs` and `platform/startup_notify.rs`: both on
  `WindowExtStartupNotify`, `None` on X11.

Everything else is the crate as published on crates.io (`.cargo_vcs_info.json` names the
upstream commit), minus its `Cargo.lock`.

**Changed on:** 2026-12-07, the ones for Wayland; 2026-12-24, the one for Windows.

**Licence:** Apache-2.0, its text in `LICENSE` beside it. It was already listed in the
third-party notices as a dependency of Slint.

**When it goes:** once a released winit asks for activation tokens with the serial of the
latest input, offers a way to have one inside the event that chose, and shows a window with
`WS_EX_NOACTIVATE` without activating it, and Slint depends on it. Then delete `vendor/winit`
and its `[patch.crates-io]` entry, and check on KDE Wayland that a browser already open comes
to the front when chosen from the picker, and on Windows that the notice of a rule leaves the
keyboard where it was.

**Updating Slint meanwhile:** the patch only applies while Slint asks for winit 0.30.13. On
a newer one, Cargo warns that it is unused: copy the new version here, carry the
`LinkUnbound:` changes over, and update this note.
