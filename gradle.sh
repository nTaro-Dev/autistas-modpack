#!/bin/sh
# Gradle con un JDK 17 en tools/ (o el JAVA_HOME que ya tengas). La cache va en ~/.gradle.
cd "$(dirname "$0")" && R="$(cygpath -m "$PWD" 2>/dev/null || pwd)"
J="$(ls -d "$R"/tools/jdk-17* 2>/dev/null | head -1)"; [ -n "$J" ] && export JAVA_HOME="$J"
G="$(ls "$R"/tools/gradle-*/bin/gradle 2>/dev/null | head -1)"
cd mod && "${G:-gradle}" --console=plain "$@"
