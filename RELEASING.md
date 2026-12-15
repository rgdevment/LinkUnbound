# Releasing

A release is a `v*` tag on a commit of `main` that CI has passed;
`.github/workflows/release.yml` does the rest and says what it needs.

## Reading a panic from a log

A panic is logged with its frames, each written as `+offset`: hexadecimal, from
the start of the binary that panicked (`?` is a frame outside it). The line's
role says which binary that is: `r` is `linkunbound-shell`, `s` is
`linkunbound-settings`.

A frame is the address the call returns to, so take one from each offset to land
on the call itself: `+1d02` is read as `1d01`. Use the binary and the symbols of
the version that logged it; any other build gives names that look right and are
not.

### Windows

The installer and the Store package carry the same build.

1. Download the `symbols-windows-<version>` artifact from the release's workflow
   run. It is kept for 90 days.
2. In a folder of their own, put its `linkunbound_shell.pdb` and
   `linkunbound_settings.pdb` next to a copy of the `.exe` files of the same
   version, taken from an installed copy or from the installer opened with 7-Zip.
3. Ask `llvm-symbolizer`, which comes with LLVM, for the function and line:

```sh
llvm-symbolizer --obj=linkunbound-shell.exe --relative-address 0x1d01
```

### macOS

The binaries keep their function names, so the shipped one is enough; it gives
the function, not the line. Take the `.dmg` of the chip that logged the panic and
add the offset to `0x100000000`, where an executable starts:

```sh
atos -o tabear.app/Contents/MacOS/linkunbound-shell -arch arm64 -l 0x100000000 0x100001d01
```

On an Intel Mac's log, use `-arch x86_64`. A name `atos` leaves starting with
`_R` is Rust's own mangling, which `llvm-cxxfilt` reads.

### Linux

The binaries keep their function names, so the shipped one is enough; it gives
the function, not the line. The `.deb` and the `.rpm` are built apart and their
binaries differ, so take the package of the format and the architecture that
logged the panic. The binaries are position-independent and start at `0`, so
the offset is the address `addr2line`, from binutils, reads:

```sh
dpkg-deb -x tabear-<version>-linux-x86_64.deb deb
addr2line -f -C -e deb/usr/bin/linkunbound-shell 0x1d01
```

An `.rpm` is unpacked into a folder of its own and read the same way:

```sh
mkdir rpm && rpm2archive - < tabear-<version>-linux-x86_64.rpm | tar -xz -C rpm
addr2line -f -C -e rpm/usr/bin/linkunbound-shell 0x1d01
```

An ARM log takes the `-linux-aarch64` package, which the same `addr2line` reads.
Logs from 2.19.0 have only `?`: Linux writes offsets from the next release on.
