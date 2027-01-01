#!/bin/sh
# Dibuja el menu, la intro y el panel social sin abrir el juego: sh interfaz/sim/fotos.sh CARPETA
set -e; cd "$(dirname "$0")/../.."; T=${1:-/tmp/autistas-fotos}; J=${JAVA_HOME:+$JAVA_HOME/bin/}; rm -rf "$T"; mkdir -p "$T/src" "$T/c" "$T/foto"; python3 interfaz/sim/gen.py "$T/src"
CP=$(find server/libraries -name '*.jar' ! -name '*-slim.jar' ! -name '*-extra.jar' | tr '\n' ':')
"${J}javac" -nowarn -proc:none -encoding UTF-8 -cp "$CP" -d "$T/c" $(find "$T/src" interfaz/com -name '*.java') interfaz/sim/Foto.java
"${J}java" -Djava.awt.headless=true -Drecursos=mod/src/main/resources -cp "$T/c:$CP" com.sinergia.client.Foto mod/src/main/resources/assets/sinergia/lang/es_es.json "$T/foto"
