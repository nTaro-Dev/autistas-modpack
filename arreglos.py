"""Compila arreglos/*.java en extra_mods/autistas-arreglos-VER.jar: arreglos entre mods (yunque de Reforged, habilidades de Epic Fight al cambiar de dimension, avatares de Figura en primera persona).
Sin Gradle: usa los nombres SRG del servidor de Forge ya instalado en server/libraries y los mods de cache/. Necesita un JDK 17."""
import json, os, shutil, subprocess, sys, tempfile, zipfile
from pathlib import Path

ROOT = Path(__file__).parent; VER, ID = "1.3.0", "autistas_arreglos"
lock = {m["slug"]: m["file"] for m in json.loads((ROOT / "lock.json").read_text(encoding="utf-8"))}
DEPS = {"epicfight": "[20.15,)", "tiered": "[1.0.12,1.1)", "unionlib": "[12.1,13)", "tacz": "[1.2,)"}
TOML = f'''modLoader="javafml"
loaderVersion="[47,)"
license="MIT"
[[mods]]
modId="{ID}"
version="{VER}"
displayName="Autistas: arreglos entre mods"
displayTest="IGNORE_ALL_VERSION"
description="El yunque ya no cierra el juego con objetos de Reforged y las habilidades de Epic Fight se conservan al cambiar de dimension. Los avatares de Figura funcionan en primera persona con Epic Fight."
''' + "".join(f'[[dependencies.{ID}]]\nmodId="{m}"\nmandatory=true\nversionRange="{v}"\nordering="AFTER"\nside="BOTH"\n' for m, v in DEPS.items())
MIXINS = {"required": True, "minVersion": "0.8", "package": "com.autistas.arreglos.mixin", "compatibilityLevel": "JAVA_17",
          "mixins": ["ReforgedMixin"], "client": ["TaczCloneMixin"], "injectors": {"defaultRequire": 1}}
# Primera persona: solo cliente y opcional (VistaPlugin mira que mods hay).
VISTA = {"required": False, "minVersion": "0.8", "package": "com.autistas.arreglos.vistamixin", "plugin": "com.autistas.arreglos.VistaPlugin", "compatibilityLevel": "JAVA_17",
         "client": ["AvatarMixin", "BrazosMixin", "CascoMixin", "FighturaMixin", "ManosMixin"], "injectors": {"defaultRequire": 0}}

# Carga en paralelo: UnionLib y Reforged de uno en uno (UnionPlugin). Opcional: si UnionLib cambia, no cierra el juego.
UNION = {"required": False, "minVersion": "0.8", "package": "com.autistas.arreglos.unionmixin", "plugin": "com.autistas.arreglos.UnionPlugin", "compatibilityLevel": "JAVA_17",
         "mixins": ["AjustesMixin", "RegistroMixin"], "injectors": {"defaultRequire": 0}}


def javac():
    home = next(iter(sorted((ROOT / "tools").glob("jdk-17*"))), None) or os.environ.get("JAVA_HOME")
    return str(Path(home) / "bin" / "javac") if home else shutil.which("javac") or "javac"


def construir(out, mixins=MIXINS, vista=VISTA):
    cp = [str(p) for p in (ROOT / "server/libraries").rglob("*.jar") if not p.name.endswith(("-slim.jar", "-extra.jar"))]
    cp += [str(ROOT / "cache" / lock[s]) for s in ("epic-fight", "tiered", "unionlib", "timeless-and-classics-zero", "first-person-model", "figura", "fightura")]
    with tempfile.TemporaryDirectory() as t:
        args = Path(t) / "args.txt"   # por fichero: la lista de jars no cabe en la linea de comandos de Windows
        args.write_text('-cp "' + os.pathsep.join(cp).replace("\\", "/") + '"\n', encoding="utf-8")
        subprocess.run([javac(), f"@{args}", "-proc:none", "-nowarn", "--release", "17", "-encoding", "UTF-8", "-d", f"{t}/c",
                        *map(str, sorted((ROOT / "arreglos").rglob("*.java")))], check=True)
        with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
            z.writestr("META-INF/MANIFEST.MF", f"Manifest-Version: 1.0\nMixinConfigs: {ID}.mixins.json,{ID}_vista.mixins.json,{ID}_union.mixins.json\nImplementation-Version: {VER}\n")
            z.writestr("META-INF/mods.toml", TOML); z.writestr(f"{ID}.mixins.json", json.dumps(mixins, indent=1)); z.writestr(f"{ID}_vista.mixins.json", json.dumps(vista, indent=1)); z.writestr(f"{ID}_union.mixins.json", json.dumps(UNION, indent=1))
            z.writestr("pack.mcmeta", json.dumps({"pack": {"pack_format": 15, "description": "Autistas: arreglos entre mods"}}))
            for f in sorted(Path(t, "c/com/autistas").rglob("*.class")): z.write(f, f.relative_to(Path(t, "c")).as_posix())
    print(out.name, out.stat().st_size, "bytes")


if __name__ == "__main__": construir(ROOT / f"extra_mods/autistas-arreglos-{VER}.jar")
