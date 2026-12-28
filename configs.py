"""Ajustes de configuracion (mismos para servidor y cliente). Edita solo las claves indicadas y falla si alguna no existe."""
import json, re, sys
from pathlib import Path


def toml(path, changes):
    s = path.read_text(encoding="utf-8")
    s = re.sub(r"^#(mixin\.perf\.dynamic_resources=)", r"\1", s, flags=re.M)
    for k, v in changes.items():
        pat = re.compile(rf'^(\s*"?{re.escape(k)}"?\s*=\s*).*$', re.M)
        s, n = pat.subn(lambda m: m[1] + v, s)
        if n != 1: sys.exit(f"{path.name}: '{k}' aparece {n} veces")
    path.write_text(s, encoding="utf-8")


def apply(cfg):
    # Improved Mobs: sube atributos y equipo, pero sin IA propia que choque con la de Epic Fight ni destroce aldeas de MCA.
    toml(cfg / "improvedmobs/common.toml", {
        "Flag Blacklist": '["BLOCKBREAK", "STEAL", "GUARDIAN", "PARROT", "LADDER", "USEITEM", "PEHKUI"]',
        "Difficulty Delay": "24000", "Punish Time Skip": "false", "Weapon Chance": "0.2", "Item Equip Chance": "0.05",
        "Max Health Increase": "2.5", "Max Damage Increase": "1.75", "Max Speed": "0.05"})
    old = json.loads((cfg / "improvedmobs/equipment.json").read_text(encoding="utf-8"))
    tiers = {"wooden": (0, 0), "stone": (400, -2), "golden": (150, 0), "iron": (120, 3), "diamond": (0, 1.2), "netherite": (0, 0.3)}
    main = {}
    for t, w in tiers.items():
        for i in ("dagger", "greatsword", "longsword", "spear", "tachi"):
            if f"epicfight:{t}_{i}" in old["MAINHAND"]: main[f"epicfight:{t}_{i}"] = list(w)
        for i in ("sword", "axe"): main[f"minecraft:{t}_{i}"] = list(w)
    old["MAINHAND"] = {k: v for k, v in main.items() if v != [0, 0]}
    for slot, kinds in (("HEAD", "helmet"), ("CHEST", "chestplate"), ("LEGS", "leggings"), ("FEET", "boots")):
        old[slot] = {f"minecraft:{t}_{kinds}": w for t, w in (("leather", [400, -2]), ("golden", [150, 0]), ("chainmail", [200, 0]), ("iron", [100, 3]), ("diamond", [0, 1]), ("netherite", [0, 0.2]))}
    (cfg / "improvedmobs/equipment.json").write_text(json.dumps(old, indent=2), encoding="utf-8")
    toml(cfg / "efmca-common.toml", {"guardsProtectFamilyMembers": "true", "guardsProtectBabies": "true"})

    # Epic Fight y Figura ya cambian el modelo del jugador: que MCA no lo haga tambien. Los guardias defienden la aldea.
    p = cfg / "mca.json"; m = json.loads(p.read_text(encoding="utf-8"))
    new = {"enableVillagerPlayerModel": False, "allowPlayerSizeAdjustment": False, "scaleEyeHeightWithPlayerHeight": False, "guardsTargetMonsters": True, "launchIntoDestiny": True}
    if new.keys() - m.keys(): sys.exit("mca.json: faltan claves")
    p.write_text(json.dumps(m | new, indent=2, ensure_ascii=False), encoding="utf-8")
    # Falling Trees: arboles altos de Terralith (hasta 51 bloques), y suelo, raices y hojas de los arboles de slime de Tinkers.
    (cfg / "falling-trees.json").write_text(json.dumps({"configVersion": 1, "maxScanRadius": 64, "maxTrunkBlocks": 768, "maxLeafBlocks": 1536,
        "extraGroundBlocks": ["#tconstruct:slimy_soil", "#tconstruct:enderbark/roots"], "extraLeafBlocks": ["tconstruct:ichor_congealed_slime"]}, indent=2), encoding="utf-8")
    toml(cfg / "fml.toml", {"versionCheck": "false"})
    if (cfg / "epicfight-client.toml").exists(): client(cfg)
    if (cfg / "simplebackups-common.toml").exists(): server(cfg)


def server(cfg):
    toml(cfg / "simplebackups-common.toml", {"timer": "180", "backupsToKeep": "6", "maxDiskSize": '"10 GB"'})
    # Skins: a quien no trae skin propia se le busca por nombre en Mojang y luego en Ely.by. Nunca pisa la de una cuenta premium.
    p = cfg / "skinrestorer/config.json"; c = json.loads(p.read_text(encoding="utf-8"))
    c["join"]["autoFetch"] |= {"enabled": True, "overrideExisting": False, "providers": ["mojang", "ely_by"]}
    p.write_text(json.dumps(c, indent=2), encoding="utf-8")


def client(cfg):
    """Rendimiento en PC de gama baja, y HUD de Epic Fight subido para no tapar el contador de balas de TaCZ."""
    toml(cfg / "epicfight-client.toml", {"ground_slams": "false", "max_hit_projectiles": "10",
         "camera_mode": '"ALWAYS_BACK"',   # la camara al hombro la lleva Shoulder Surfing
         "weapon_innate_y": "90", "passives_y": "78", "stamina_bar_y": "52"})
    toml(cfg / "tacz-client.toml", {"GunLodRenderDistance": "16", "BulletHoleParticleLife": "100", "HitParticleMaxDistance": "32", "TargetRenderDistance": "48"})
    toml(cfg / "improvedmobs/client.toml", {"Gui Y": "130", "Text Scale": "0.75", "Difficulty color": '"RED"'})   # debajo del minimapa
    toml(cfg / "shouldersurfing-client.toml", {"default_perspective": '"SHOULDER_SURFING"'})
    toml(cfg / "ssrcamerafixes-client.toml", {"aimKeys": '["key.irons_spellbooks.spellbook_cast", "key.irons_spellbooks.spell_quick_cast_*"]'})
    toml(cfg / "flywheel-client.toml", {"lightSmoothness": '"FLAT"'})
    toml(cfg / "modernfix-mixins.properties", {"mixin.perf.dynamic_resources": "true"})   # modelos bajo demanda: mucha menos RAM
    p = cfg / "embeddium-options.json"; o = json.loads(p.read_text())
    o["quality"] |= {"weather_quality": "FAST", "leaves_quality": "FAST", "enable_vignette": False}
    p.write_text(json.dumps(o, indent=2))


if __name__ == "__main__": apply(Path(sys.argv[1]))
