#!/bin/sh
# Genera arte, interfaz y datapack, compila el mod y lo deja en extra_mods.
set -e
cd "$(dirname "$0")"
python arte.py; python manga_ui.py; python build_sinergia.py
sh gradle.sh jar > /dev/null
rm -f extra_mods/sinergia-*.jar; cp mod/build/libs/sinergia-2.0.0.jar extra_mods/; ls -l extra_mods | tail -n +2
