#!/bin/sh
# Genera arte, interfaz y datapack, compila los mods propios, da volumen a los objetos y los deja en extra_mods.
set -e
cd "$(dirname "$0")"
python arte.py; python manga_ui.py; python build_sinergia.py
sh gradle.sh jar > /dev/null
rm -f extra_mods/autistas-*.jar; cp mod/build/libs/autistas-2.2.0.jar extra_mods/; python sinergia.py; python guardia.py; python versiones.py; python arreglos.py; python tresd.py; ls -l extra_mods | tail -n +2
