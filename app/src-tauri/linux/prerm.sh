#!/bin/sh
# A .deb says remove and an .rpm says 0 when the package goes; an upgrade leaves the running copies alone.
case "$1" in
  remove | 0) ;;
  *) exit 0 ;;
esac

for process in /proc/[0-9]*; do
  case "$(readlink "$process/exe" 2> /dev/null)" in
    /usr/bin/linkunbound-shell | /usr/bin/linkunbound-settings | "/usr/bin/linkunbound-shell (deleted)" | "/usr/bin/linkunbound-settings (deleted)") kill "${process#/proc/}" 2> /dev/null || true ;;
  esac
done
exit 0
