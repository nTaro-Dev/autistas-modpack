"""Crea entrega/Autistas-Cliente.zip (todo incluido, cualquier launcher), Autistas-Cliente.mrpack y entrega/Autistas-Servidor.zip a partir de lock.json, rp.json y las configs probadas."""
import json, re, zipfile
from pathlib import Path
ROOT = Path(__file__).parent; OUT = ROOT / "entrega"; OUT.mkdir(exist_ok=True)
VER, FORGE = "3.1.0", "47.4.29"
lock = json.loads((ROOT / "lock.json").read_text(encoding="utf-8")); rp = json.loads((ROOT / "rp.json").read_text())
extra = {p.name: p for p in (ROOT / "extra_mods").glob("*.jar")}
PROPIOS = ["autistas-ligero.zip", "autistas-3d.zip", "autistas-crepusculo.zip"]   # resource packs del pack: ligero.py, tresd.py e interfaz.py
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
    for f in PROPIOS: z.write(ROOT / "cache/rp" / f, "overrides/resourcepacks/" + f)
    config(z, ROOT / "client/config", "overrides/config"); config(z, ROOT / "client/defaultconfigs", "overrides/defaultconfigs"); z.write(ROOT / "client/options.txt", "overrides/options.txt")

# Zip universal: se extrae tal cual como carpeta de juego, sin descargar nada
with zipfile.ZipFile(OUT / "Autistas-Cliente.zip", "w", zipfile.ZIP_DEFLATED) as z:
    for m in lock:
        if m["side"] != "server" and m["file"] not in extra: z.write(ROOT / "cache" / m["file"], "mods/" + m["file"])
    for n, p in extra.items(): z.write(p, "mods/" + n)
    for f in [r["file"] for r in rp] + PROPIOS: z.write(ROOT / "cache/rp" / f, "resourcepacks/" + f)
    config(z, ROOT / "client/config", "config"); config(z, ROOT / "client/defaultconfigs", "defaultconfigs"); z.write(ROOT / "client/options.txt", "options.txt"); z.write(ROOT / "README.md", "LEEME.md")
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
JVM = """# Memoria del servidor: con 235 mods necesita unos 5 GB; sube -Xmx a 8G si juegan mas de 5 personas y la PC lo permite.
-Xms3G
-Xmx6G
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
    # Ida y vuelta al mismo precio: con la receta normal (4 hilos = 1 lana) se sacaria hilo infinito.
    "autistas-lana-hilo": ("Autistas: 1 lana = 9 hilos, en los dos sentidos", "hilo_de_lana",
        {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": [{"tag": "minecraft:wool"}], "result": {"item": "minecraft:string", "count": 9}},
        {"minecraft/recipes/white_wool_from_string": {"type": "minecraft:crafting_shaped", "category": "building", "key": {"#": {"item": "minecraft:string"}}, "pattern": ["###", "###", "###"], "result": {"item": "minecraft:white_wool"}, "show_notification": True}}),
}

# Hitbox de la Antitheus (Weapons of Miracles): la de serie solo cubre la hoja, de 1,1 a 2,3 bloques de la mano. Esta va de la empunadura a la punta y es mas ancha. Epic Fight la envia a los clientes.
ANTITHEUS = {"attributes": {"common": {"armor_negation": 20.0, "impact": 2.1, "max_strikes": 6}}, "collider": {"number": 5, "size": [0.45, 1.45, 1.8], "center": [0.0, -0.05, -0.8]}, "type": "wom:antitheus"}

# Anuncios en grande: `anuncio Texto` o, sin el mod propio, `data modify storage autistas:anuncio texto set value "Texto"`. El tick lo muestra y lo borra.
TIT = lambda sub, color, extra="": ["title @a times 10 90 20", 'title @a subtitle ' + sub, 'title @a title {"text":"%s","color":"%s","bold":true}' % (extra or "ANUNCIO", color)]
SON = "execute as @a at @s run playsound minecraft:%s master @s ~ ~ ~ 1 %s"
NBT = '{"storage":"autistas:anuncio","nbt":"%s","color":"%s"%s}'
ANUNCIOS = {
    "tick": ["execute if data storage autistas:anuncio texto run function anuncio:mostrar"],
    "mostrar": ["execute unless data storage autistas:anuncio titulo run data modify storage autistas:anuncio titulo set value \"ANUNCIO\"", "title @a times 10 110 20",
                "title @a subtitle " + NBT % ("texto", "white", ""), "title @a title " + NBT % ("titulo", "gold", ',"bold":true'),
                'tellraw @a [{"text":"[","color":"dark_gray"},%s,{"text":"] ","color":"dark_gray"},%s]' % (NBT % ("titulo", "gold", ',"bold":true'), NBT % ("texto", "white", "")),
                SON % ("block.bell.use", "0.8"), SON % ("block.note_block.chime", "1.2"), "data remove storage autistas:anuncio texto", "data remove storage autistas:anuncio titulo"],
    "reinicio": TIT('{"text":"Volvemos en un momento","color":"white"}', "aqua", "REINICIO DEL SERVIDOR") + [SON % ("block.beacon.power_select", "1")],
    "mantenimiento": TIT('{"text":"Cierre temporal por actualización","color":"white"}', "red", "MANTENIMIENTO") + [SON % ("block.bell.use", "0.7")],
    "abierto": TIT('{"text":"La actualización ya está puesta. ¡A jugar!","color":"white"}', "green", "SERVIDOR ABIERTO") + [SON % ("ui.toast.challenge_complete", "1")],
    "cierre": TIT('{"text":"El servidor cierra en 1 minuto","color":"white"}', "red", "CIERRE TEMPORAL") + [SON % ("block.bell.use", "0.8"), "schedule function anuncio:cierre/30 30s", "schedule function anuncio:cierre/10 50s"]
              + ["schedule function anuncio:cierre/%d %ds" % (n, 60 - n) for n in (5, 4, 3, 2, 1)],
    "cancelar": ["schedule clear anuncio:cierre/%d" % n for n in (30, 10, 5, 4, 3, 2, 1)] + TIT('{"text":"El servidor sigue abierto","color":"white"}', "green", "CIERRE CANCELADO"),
    **{"cierre/%d" % n: TIT('{"text":"El servidor cierra en %d segundos","color":"white"}' % n, "red", "CIERRE TEMPORAL") + [SON % ("block.bell.use", "0.8")] for n in (30, 10)},
    **{"cierre/%d" % n: ["title @a times 0 20 5", 'title @a subtitle {"text":"Cerrando el servidor","color":"white"}', 'title @a title {"text":"%d","color":"red","bold":true}' % n, SON % ("block.note_block.hat", "1")] for n in (5, 4, 3, 2, 1)},
}
with zipfile.ZipFile(OUT / "Autistas-Servidor.zip", "w", zipfile.ZIP_DEFLATED) as z:
    S = ROOT / "server"
    for f in sorted((S / "libraries").rglob("*")):
        if f.is_file(): z.write(f, f.relative_to(S).as_posix())
    for m in lock:
        if m["side"] != "client" and m["file"] not in extra: z.write(ROOT / "cache" / m["file"], "mods/" + m["file"])
    for n, p in extra.items(): z.write(p, "mods/" + n)
    config(z, S / "config", "config"); config(z, S / "defaultconfigs", "defaultconfigs")
    for n, (desc, receta, obj, *mas) in DATAPACKS.items():
        z.writestr(f"world/datapacks/{n}/pack.mcmeta", json.dumps({"pack": {"pack_format": 15, "description": desc}}))
        z.writestr(f"world/datapacks/{n}/data/autistas/recipes/{receta}.json", json.dumps(obj, indent=1))
        for ruta, o in (mas[0] if mas else {}).items(): z.writestr(f"world/datapacks/{n}/data/{ruta}.json", json.dumps(o, indent=1))
    z.writestr("world/datapacks/autistas-antitheus/pack.mcmeta", json.dumps({"pack": {"pack_format": 15, "description": "Autistas: la Antitheus golpea con toda el arma"}}))
    z.writestr("world/datapacks/autistas-antitheus/data/wom/capabilities/weapons/antitheus.json", json.dumps(ANTITHEUS, indent=1))
    z.writestr("world/datapacks/autistas-anuncios/pack.mcmeta", json.dumps({"pack": {"pack_format": 15, "description": "Autistas: anuncios en grande desde la consola"}}))
    z.writestr("world/datapacks/autistas-anuncios/data/minecraft/tags/functions/tick.json", json.dumps({"values": ["anuncio:tick"]}))
    for n, l in ANUNCIOS.items(): z.writestr(f"world/datapacks/autistas-anuncios/data/anuncio/functions/{n}.mcfunction", "\n".join(l) + "\n")
    z.writestr("iniciar.sh", SH); z.writestr("iniciar.bat", BAT.replace("\n", "\r\n")); z.writestr("user_jvm_args.txt", JVM)
    z.writestr("eula.txt", "eula=true\n"); z.writestr("server.properties", PROPS)
    z.write(ROOT / "README.md", "LEEME.md")
for f in OUT.iterdir(): print(f.name, round(f.stat().st_size / 1e6, 1), "MB")
