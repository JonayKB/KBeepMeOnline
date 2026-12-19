#!/bin/sh
# Carga uinput y aplica la regla de udev sin reiniciar.
modprobe uinput 2>/dev/null || true
udevadm control --reload-rules 2>/dev/null || true
udevadm trigger --name-match=uinput 2>/dev/null || true
exit 0
