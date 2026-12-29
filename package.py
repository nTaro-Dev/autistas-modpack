"""Crea entrega/Autistas-Cliente.zip (todo incluido, cualquier launcher), Autistas-Cliente.mrpack y entrega/Autistas-Servidor.zip a partir de lock.json, rp.json y las configs probadas."""
import json, re, zipfile
from pathlib import Path
ROOT = Path(__file__).parent; OUT = ROOT / "entrega"; OUT.mkdir(exist_ok=True)
VER, FORGE = "2.3.0", "47.4.29"
lock = json.loads((ROOT / "lock.json").read_text(encoding="utf-8")); rp = json.loads((ROOT / "rp.json").read_text())
for m in lock:   # sin url = su autor no permite redistribuirlo: no entra en los zips
    if not m["url"]: print("APARTE, no va en los zips:", m["file"], "->", f"https://www.curseforge.com/minecraft/mc-mods/{m['slug']}/files/{m['fileID']}")
lock = [m for m in lock if m["url"]]
extra = {p.name: p for p in (ROOT / "extra_mods").glob("*.jar")}
SKIP = {"voicechat-client.properties", "username-cache.json", "category-volumes.properties", "player-volumes.properties", "mojang_profile_cache.json", "ServerCommunicationHelper.dll", "buildcraft-update-checker.json", "embeddium-fingerprint.json", "xaeropatreon.txt"}   # se regeneran solos


def config(z, src, dst):
    for f in sorted(src.rglob("*")):
        if f.is_file() and f.name not in SKIP and not f.name.endswith(".bak"): z.write(f, f"{dst}/{f.relative_to(src).as_posix()}")


with zipfile.ZipFile(OUT / "Autistas-Cliente.mrpack", "w", zipfile.ZIP_DEFLATED) as z:
    files = []
    for m in lock:
        if m["side"] == "server" or m["file"] in extra: continue
        if m["key"].startswith("mr:"):
            files.append({"path": "mods/" + m["file"], "hashes": {"sha1": m["sha1"], "sha512": m["sha512"]}, "env": {"client": "required", "server": "unsupported" if m["side"] == "client" else "required"},
                          "downloads": [m["url"]], "fileSize": m["size"]})
        else: z.write(ROOT / "cache" / m["file"], "overrides/mods/" + m["file"])
    for n, p in extra.items(): z.write(p, "overrides/mods/" + n)
    for r in rp:
        files.append({"path": "resourcepacks/" + r["file"], "hashes": {"sha1": r["sha1"], "sha512": r["sha512"]}, "env": {"client": "required", "server": "unsupported"}, "downloads": [r["url"]], "fileSize": r["size"]})
    z.writestr("modrinth.index.json", json.dumps({"formatVersion": 1, "game": "minecraft", "versionId": VER, "name": "Autistas", "summary": "Combate Epic Fight, magia, armas, industria y aldeas vivas. Forge 1.20.1.",
                                                  "files": files, "dependencies": {"minecraft": "1.20.1", "forge": FORGE}}, indent=1))
    z.write(ROOT / "cache/rp/autistas-manga.zip", "overrides/resourcepacks/autistas-manga.zip")
    config(z, ROOT / "client/config", "overrides/config"); z.write(ROOT / "client/options.txt", "overrides/options.txt")

# Zip universal: se extrae tal cual como carpeta de juego, sin descargar nada
with zipfile.ZipFile(OUT / "Autistas-Cliente.zip", "w", zipfile.ZIP_DEFLATED) as z:
    for m in lock:
        if m["side"] != "server" and m["file"] not in extra: z.write(ROOT / "cache" / m["file"], "mods/" + m["file"])
    for n, p in extra.items(): z.write(p, "mods/" + n)
    for f in [r["file"] for r in rp] + ["autistas-manga.zip"]: z.write(ROOT / "cache/rp" / f, "resourcepacks/" + f)
    config(z, ROOT / "client/config", "config"); z.write(ROOT / "client/options.txt", "options.txt"); z.write(ROOT / "README.md", "LEEME.md")
    z.write(ROOT / f"cache/forge-1.20.1-{FORGE}-installer.jar", f"forge-1.20.1-{FORGE}-installer.jar")

PROPS = """motd=Autistas - Forge 1.20.1
difficulty=normal
view-distance=8
simulation-distance=5
allow-flight=true
max-tick-time=180000
spawn-protection=0
entity-broadcast-range-percentage=80
online-mode=true
"""
BAT = """@echo off
rem Forge 1.20.1 necesita Java 17. Usa el del launcher de CurseForge si existe; si no, el "java" del sistema.
set "J=java"
set intentos=0
if exist "%USERPROFILE%\\curseforge\\minecraft\\Install\\java\\java-runtime-gamma\\bin\\java.exe" set "J=%USERPROFILE%\\curseforge\\minecraft\\Install\\java\\java-runtime-gamma\\bin\\java.exe"
cd /d "%~dp0"
:arranque
"%J%" @user_jvm_args.txt @libraries/net/minecraftforge/forge/1.20.1-47.4.29/win_args.txt nogui %*
if %errorlevel% equ 0 goto fin
set /a intentos+=1
if %intentos% geq 5 goto fin
echo El servidor se cerro con un error. Intento %intentos% de 5: reinicia en 10 s. Ctrl+C para cancelar.
timeout /t 10 /nobreak >nul
goto arranque
:fin
pause
"""
JVM = """# Memoria del servidor: sube -Xmx a 6G si juegan mas de 5 personas y la PC lo permite.
-Xms2G
-Xmx4G
# Recolector de basura ajustado a servidores de Minecraft: pausas cortas y constantes.
-XX:+UseG1GC
-XX:+ParallelRefProcEnabled
-XX:MaxGCPauseMillis=200
-XX:+UnlockExperimentalVMOptions
-XX:+DisableExplicitGC
-XX:G1NewSizePercent=30
-XX:G1MaxNewSizePercent=40
-XX:G1HeapRegionSize=8M
-XX:G1ReservePercent=20
-XX:G1HeapWastePercent=5
-XX:G1MixedGCCountTarget=4
-XX:InitiatingHeapOccupancyPercent=15
-XX:G1MixedGCLiveThresholdPercent=90
-XX:SurvivorRatio=32
-XX:MaxTenuringThreshold=1
-XX:+PerfDisableSharedMem
"""
SH = """#!/bin/sh
# Necesita Java 17 en el PATH. Reinicia hasta 5 veces si se cierra con error.
cd "$(dirname "$0")" || exit 1
n=0
until java @user_jvm_args.txt @libraries/net/minecraftforge/forge/1.20.1-47.4.29/unix_args.txt nogui "$@"; do
  n=$((n + 1)); [ "$n" -ge 5 ] && exit 1
  echo "El servidor se cerro con un error. Intento $n de 5: reinicia en 10 s."; sleep 10
done
"""
# Datapacks del mundo del servidor: se cargan solos y se pueden quitar con /datapack disable
DATAPACKS = {
    "autistas-bambu-carbon": ("Autistas: el bambu se quema en el horno y da carbon vegetal", "carbon_vegetal_de_bambu",
        {"type": "minecraft:smelting", "category": "misc", "ingredient": {"item": "minecraft:bamboo"}, "result": "minecraft:charcoal", "experience": 0.15, "cookingtime": 200}),
    "autistas-carne-cuero": ("Autistas: 1 carne podrida se convierte en 2 de cuero", "cuero_de_carne_podrida",
        {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": [{"item": "minecraft:rotten_flesh"}], "result": {"item": "minecraft:leather", "count": 2}}),
}
with zipfile.ZipFile(OUT / "Autistas-Servidor.zip", "w", zipfile.ZIP_DEFLATED) as z:
    S = ROOT / "server"
    for f in sorted((S / "libraries").rglob("*")):
        if f.is_file(): z.write(f, f.relative_to(S).as_posix())
    for m in lock:
        if m["side"] != "client" and m["file"] not in extra: z.write(ROOT / "cache" / m["file"], "mods/" + m["file"])
    for n, p in extra.items(): z.write(p, "mods/" + n)
    config(z, S / "config", "config")
    for n, (desc, receta, obj) in DATAPACKS.items():
        z.writestr(f"world/datapacks/{n}/pack.mcmeta", json.dumps({"pack": {"pack_format": 15, "description": desc}}))
        z.writestr(f"world/datapacks/{n}/data/autistas/recipes/{receta}.json", json.dumps(obj, indent=1))
    z.writestr("iniciar.sh", SH); z.writestr("iniciar.bat", BAT.replace("\n", "\r\n")); z.writestr("user_jvm_args.txt", JVM)
    z.writestr("eula.txt", "eula=true\n"); z.writestr("server.properties", PROPS)
    z.write(ROOT / "README.md", "LEEME.md")
for f in OUT.iterdir(): print(f.name, round(f.stat().st_size / 1e6, 1), "MB")
