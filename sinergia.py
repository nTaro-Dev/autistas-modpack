"""Pone los datos de mod/src/main/resources (build_sinergia.py) en el mod propio ya compilado, sin Gradle: extra_mods/autistas-VER.jar.
Las pantallas (menu, intro, botones, panel social) salen de interfaz/: se compilan con interfaz/sim/fotos.sh y sus .class van en interfaz/clases."""
import re, zipfile
from pathlib import Path
ROOT = Path(__file__).parent; VER = "3.1.0"; RES = ROOT / "mod/src/main/resources"
viejo = next(p for p in sorted((ROOT / "extra_mods").glob("autistas-[0-9]*.jar"), reverse=True)); out = ROOT / f"extra_mods/autistas-{VER}.jar"
z = zipfile.ZipFile(viejo); F = {n: z.read(n) for n in z.namelist() if not n.endswith("/") and not n.startswith("data/")}
F["META-INF/mods.toml"] = re.sub(r'(?m)^version="[^"]+"', f'version="{VER}"', (RES / "META-INF/mods.toml").read_text(encoding="utf-8"), count=1).encode()
F["META-INF/MANIFEST.MF"] = re.sub(rb"Implementation-Version: \S+", f"Implementation-Version: {VER}".encode(), F["META-INF/MANIFEST.MF"])
F = {n: b for n, b in F.items() if not n.startswith(("assets/sinergia/", "com/sinergia/client/MenuPrincipal", "com/sinergia/client/BotonManga", "com/sinergia/client/Intro", "com/sinergia/client/PantallaSocial")) and n != "logo.png"}
F["logo.png"] = (RES / "logo.png").read_bytes()
F.update({f.relative_to(RES).as_posix(): f.read_bytes() for f in sorted((RES / "assets").rglob("*")) if f.is_file()})
F.update({f.relative_to(ROOT / "interfaz/clases").as_posix(): f.read_bytes() for f in (ROOT / "interfaz/clases").rglob("*.class")})
F.update({f.relative_to(RES).as_posix(): f.read_bytes() for f in sorted((RES / "data").rglob("*")) if f.is_file()}); z.close()
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
    for n in ["META-INF/MANIFEST.MF"] + sorted(set(F) - {"META-INF/MANIFEST.MF"}): z.writestr(n, F[n])
for p in (ROOT / "extra_mods").glob("autistas-[0-9]*.jar"):
    if p != out: p.unlink()
print(out.name, len(F), "archivos")
