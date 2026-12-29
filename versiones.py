"""Compila versiones/Versiones.java en extra_mods/autistas-versiones-VER.jar. Sin Gradle: usa server/libraries. Necesita un JDK 17."""
import os, shutil, subprocess, tempfile, zipfile
from pathlib import Path
ROOT = Path(__file__).parent; VER = "1.0.0"
home = next(iter(sorted((ROOT / "tools").glob("jdk-17*"))), None) or os.environ.get("JAVA_HOME")
javac = str(Path(home) / "bin" / "javac") if home else shutil.which("javac") or "javac"
cp = [str(p) for p in (ROOT / "server/libraries").rglob("*.jar") if p.name.startswith(("fmlloader-1.20.1-47.4.29", "modlauncher-", "maven-artifact-", "securejarhandler-"))]
out = ROOT / f"extra_mods/autistas-versiones-{VER}.jar"
with tempfile.TemporaryDirectory() as t:
    subprocess.run([javac, "-cp", os.pathsep.join(cp), "-proc:none", "-nowarn", "--release", "17", "-encoding", "UTF-8", "-d", t, str(ROOT / "versiones/Versiones.java")], check=True)
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("META-INF/MANIFEST.MF", f"Manifest-Version: 1.0\nAutomatic-Module-Name: autistas_versiones\nImplementation-Version: {VER}\n")
        z.writestr("META-INF/services/cpw.mods.modlauncher.api.ITransformationService", "com.autistas.versiones.Versiones\n")
        for f in sorted(Path(t).rglob("*.class")): z.write(f, f.relative_to(t).as_posix())
print(out.name, out.stat().st_size, "bytes")
