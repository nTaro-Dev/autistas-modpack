#!/bin/sh
# Genera arte, interfaz y datapack, compila los mods propios, da volumen a los objetos y los deja en extra_mods.
set -e
cd "$(dirname "$0")"
python arte27.py; python interfaz.py; python build_sinergia.py
sh interfaz/sim/fotos.sh; for c in MenuPrincipal BotonManga Intro PantallaSocial; do cp /tmp/autistas-fotos/c/com/sinergia/client/$c.class interfaz/clases/com/sinergia/client/; done; python jefes.py; python sinergia.py; python guardia.py; python versiones.py; python arreglos.py; python stats.py; python tresd.py; python ligero.py; ls -l extra_mods | tail -n +2
