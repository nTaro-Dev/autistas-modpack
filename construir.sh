#!/bin/sh
# Genera arte, interfaz y datapack, compila el mod y lo deja en extra_mods.
set -e
cd "$(dirname "$0")"
python arte.py; python manga_ui.py; python build_sinergia.py
sh gradle.sh jar > /dev/null
rm -f extra_mods/autistas-*.jar; cp mod/build/libs/autistas-2.1.1.jar extra_mods/; ls -l extra_mods | tail -n +2
