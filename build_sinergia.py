"""Genera el datapack dentro del mod (mod/src/main/resources/data): asi se carga solo en cualquier mundo, en servidor y en cliente."""
import json, re, shutil, zipfile
from pathlib import Path

ROOT = Path(__file__).parent
lock = {m["slug"]: m["file"] for m in json.loads((ROOT / "lock.json").read_text(encoding="utf-8"))}
jar = lambda slug: zipfile.ZipFile(ROOT / "cache" / lock[slug])
F = {}


def put(path, obj): F[path] = json.dumps(obj, indent=1, ensure_ascii=False)
def tag(t): return {"tag": t}
def item(i): return {"item": i}
def opcional(i): return {"id": i, "required": False}


# --- 1. Armas de otros mods con estilo de Epic Fight
def weapon(iid, typ, negation, impact, strikes):
    ns, name = iid.split(":")
    a = {"armor_negation": negation, "impact": impact, "max_strikes": strikes}
    put(f"data/{ns}/capabilities/weapons/{name}.json", {"type": typ, "attributes": {"one_hand": a, "two_hand": a}})


for i, t in enumerate(("flint", "golden", "iron", "diamond", "netherite")):
    weapon(f"farmersdelight:{t}_knife", "epicfight:dagger", (0, 0, 10, 20, 30)[i], 0.5 + 0.1 * i, 1)
for n, typ, neg, imp, st in (("claymore", "epicfight:greatsword", 15, 3.0, 3), ("keeper_flamberge", "epicfight:greatsword", 20, 3.2, 3),
                             ("legionnaire_flamberge", "epicfight:greatsword", 20, 3.2, 3), ("amethyst_rapier", "epicfight:longsword", 25, 1.2, 1),
                             ("spellbreaker", "epicfight:longsword", 20, 1.8, 2), ("boreal_blade", "epicfight:tachi", 15, 2.0, 2),
                             ("decrepit_scythe", "epicfight:spear", 10, 2.2, 3)):
    weapon("irons_spellbooks:" + n, typ, neg, imp, st)
# Mobs de otros mods con animaciones y combate de Epic Fight. Solo humanoides que usan el modelo de su equivalente vanilla.
for preset, mobs in {
    "zombie": ("irons_spellbooks:summoned_zombie", "irons_spellbooks:catacombs_zombie", "variantsandventures:gelid", "variantsandventures:thicket"),
    "skeleton": ("irons_spellbooks:summoned_skeleton", "variantsandventures:verdant", "variantsandventures:murk"),
    "vindicator": ("irons_spellbooks:magehunter_vindicator", "illagerinvasion:basher"),
    "vex": ("irons_spellbooks:summoned_vex",),
}.items():
    for m in mobs:
        ns, name = m.split(":")
        put(f"data/{ns}/epicfight_mobpatch/{name}.json", {"preset": "minecraft:" + preset})


# --- 2. Mobs que lanzan hechizos de Iron's (pocos, nivel 1, para no saturar la CPU)
def caster(name, entities, chance, spells, interval=(160, 300), rng=(4, 16)):
    put(f"data/sinergia/mobspells/profiles/{name}.json", {
        "priority": 5, "entities": entities, "difficulties": ["normal", "hard"], "chance": chance, "interval_ticks": list(interval),
        "requires_target": True, "range": list(rng), "line_of_sight": True, "windup_ticks": 20, "windup_sound": "minecraft:entity.evoker.prepare_attack",
        "spells": [{"spell": "irons_spellbooks:" + s, "level": 1, "weight": w, "cooldown_ticks": cd} | ex for s, w, cd, ex in spells]})


heal = ("heal", 1, 400, {"requires_target": False, "max_health_pct": 0.5})
caster("zombis", ["minecraft:zombie", "minecraft:drowned"], 0.05, [("blood_slash", 2, 200, {}), ("firebolt", 1, 160, {})])
caster("husk", ["minecraft:husk"], 0.08, [("firebolt", 1, 160, {})])
caster("esqueletos", ["minecraft:skeleton"], 0.06, [("magic_arrow", 1, 260, {})])
caster("strays", ["minecraft:stray"], 0.10, [("icicle", 1, 160, {})])
caster("brujas", ["minecraft:witch"], 0.35, [("poison_arrow", 2, 220, {}), ("acid_orb", 1, 260, {}), heal])
caster("illagers", ["minecraft:pillager", "minecraft:vindicator"], 0.10, [("magic_missile", 1, 200, {}), heal])
caster("illagers_magos", ["illagerinvasion:necromancer", "illagerinvasion:sorcerer", "illagerinvasion:archivist"], 0.35, [("magic_missile", 2, 200, {}), ("fang_strike", 1, 260, {}), heal])
caster("variantes_frias", ["variantsandventures:gelid"], 0.15, [("icicle", 1, 160, {})])
caster("variantes_verdes", ["variantsandventures:thicket", "variantsandventures:verdant"], 0.12, [("poison_arrow", 1, 220, {})])
caster("variantes_oscuras", ["variantsandventures:murk"], 0.12, [("magic_missile", 1, 200, {})])
caster("piglins", ["minecraft:piglin", "minecraft:piglin_brute"], 0.08, [("firebolt", 1, 180, {})])

# --- 3. Municion de TaCZ fabricada en cadena con Create (20% mas rendimiento que la mesa de armero)
for ammo, copper, powder, iron, out in (("9mm", 8, 1, 0, 50), ("45acp", 8, 1, 0, 40), ("556x45", 8, 2, 0, 32), ("762x39", 8, 2, 0, 28), ("12g", 6, 3, 6, 10)):
    put(f"data/sinergia/recipes/create/municion_{ammo}.json", {
        "type": "create:mixing", "conditions": [{"type": "forge:mod_loaded", "modid": "tacz"}],
        "ingredients": [tag("forge:plates/copper")] * copper + [tag("forge:gunpowder")] * powder + [tag("forge:nuggets/iron")] * iron,
        "results": [{"item": "tacz:ammo", "count": out, "nbt": json.dumps({"AmmoId": "tacz:" + ammo})}]})
# Magia industrial: esencia arcana con Create
put("data/sinergia/recipes/create/esencia_arcana.json", {
    "type": "create:mixing", "heatRequirement": "heated",
    "ingredients": [item("minecraft:amethyst_shard"), item("minecraft:lapis_lazuli"), item("minecraft:glowstone_dust")],
    "results": [{"item": "irons_spellbooks:arcane_essence", "count": 2}]})
# Engranajes de BuildCraft con la mezcladora/prensa de Create
for mat, base, ing in (("iron", "stone", "forge:ingots/iron"), ("gold", "iron", "forge:ingots/gold"), ("diamond", "gold", "forge:gems/diamond")):
    put(f"data/sinergia/recipes/create/engranaje_{mat}.json", {
        "type": "create:compacting", "ingredients": [item(f"buildcraftcore:gears/gear_{base}")] + [tag(ing)] * 3,
        "results": [{"item": f"buildcraftcore:gears/gear_{mat}"}]})

# --- 4. Tags: engranajes de BuildCraft en la fundicion de Tinkers y una llave que sirve para ambos mods
for t in ("stone", "wood", "iron", "gold", "diamond"):
    put(f"data/forge/tags/items/gears/{t}.json", {"values": [opcional(f"buildcraftcore:gears/gear_{t}")]})
put("data/forge/tags/items/gears.json", {"values": [f"#forge:gears/{t}" for t in ("stone", "wood", "iron", "gold", "diamond")]})
put("data/forge/tags/items/tools/wrench.json", {"values": [opcional("buildcraftcore:wrench")]})
put("data/c/tags/items/tools/wrench.json", {"values": [opcional("create:wrench")]})

# --- 4b. Reforged (Tiered) reparte cualidades por tag, y estas armas y armaduras no llevan ninguno.
niveles = ("wooden", "stone", "golden", "iron", "diamond", "netherite")
put("data/minecraft/tags/items/swords.json", {"values": [opcional(i) for i in
    [f"epicfight:{t}_{w}" for t in niveles for w in ("dagger", "greatsword", "longsword", "tachi")] + ["epicfight:uchigatana"]
    + [f"farmersdelight:{t}_knife" for t in ("flint", "golden", "iron", "diamond", "netherite")]
    + [f"wom:{w}" for w in ("agony", "evil_tachi", "gesetz", "herrscher", "hollow_longsword", "moonless", "napoleon", "nova", "orbit", "ruine", "satsujin", "solar", "tormented_mind")]]})
put("data/minecraft/tags/items/axes.json", {"values": [opcional(f"wom:{t}_greataxe") for t in ("golden", "iron", "diamond", "netherite")]})
put("data/c/tags/items/tools/spears.json", {"values": ["minecraft:trident"] + [opcional(i) for i in [f"epicfight:{t}_spear" for t in niveles] + [f"wom:{t}_staff" for t in niveles]
    + [f"irons_spellbooks:{s}_staff" for s in ("blood", "graybeard", "ice", "pyrium")]]})
put("data/c/tags/items/tools/bows.json", {"values": ["#forge:tools/bows"]})
put("data/c/tags/items/shields.json", {"values": ["#forge:tools/shields"]})
for parte, forge in (("head", "helmets"), ("chest", "chestplates"), ("leg", "leggings"), ("foot", "boots")):
    put(f"data/minecraft/tags/items/{parte}_armor.json", {"values": [f"#forge:armors/{forge}"]})

# --- 4c. Reforged pide atributos de 1.20.5 para el alcance: en 1.20.1 no existen y las cualidades Extended y Berserk salian vacias.
z = jar("tiered")
for n in z.namelist():
    if n.startswith("data/tiered/tiered_modifiers/tiers/") and b"interaction_range" in z.read(n):
        F[n] = z.read(n).decode().replace("minecraft:player.block_interaction_range", "forge:block_reach").replace("minecraft:player.entity_interaction_range", "forge:entity_reach")
# Los martillos para cambiar de cualidad solo se conseguian por 64 esmeraldas y de uno en uno: ahora tambien se fabrican.
for martillo, centro in (("armorers", "leather"), ("toolsmiths", "flint"), ("weaponsmiths", "gold_ingot")):
    put(f"data/sinergia/recipes/{martillo}_hammer.json", {"type": "minecraft:crafting_shaped", "category": "equipment", "pattern": ["BCB", " S ", " S "],
        "key": {"B": item("minecraft:iron_block"), "C": item("minecraft:" + centro), "S": item("minecraft:stick")}, "result": item(f"tiered:{martillo}_hammer")})

# --- 4d. Menas que su mod no marca como tales: asi Ore Harvester (y cualquier otro mod) las reconoce.
for t in ("blocks", "items"):
    put(f"data/forge/tags/{t}/ores.json", {"values": [opcional("create_new_age:thorium_ore"), opcional("irons_spellbooks:arcane_debris")]})

# --- 5. Regalos de MCA: magia para bibliotecarios y clerigos, armas de Epic Fight para guardias
put("data/irons_spellbooks/gifts/magia.json", {
    "conditions": [{"age_group": "child", "satisfaction_boost": -10}, {"profession": "minecraft:librarian", "satisfaction_boost": 25},
                   {"profession": "minecraft:cleric", "satisfaction_boost": 20}],
    "items": {"irons_spellbooks:arcane_essence": 8, "irons_spellbooks:common_ink": 10, "irons_spellbooks:uncommon_ink": 15,
              "irons_spellbooks:rare_ink": 20, "irons_spellbooks:epic_ink": 25}})
swords = json.loads(jar("minecraft-comes-alive-reborn").read("data/mca/gifts/swords.json"))
swords["items"] = {f"epicfight:{t}_{w}": v for t, v in (("iron", 20), ("diamond", 25), ("netherite", 30)) for w in ("dagger", "greatsword", "longsword", "spear", "tachi")}
put("data/epicfight/gifts/armas.json", swords)

# --- 6. Id mal escrito en Naturalist (la tortuga no soltaba nada en 1.20.1)
F["data/naturalist/loot_tables/entities/tortoise.json"] = jar("naturalist").read("data/naturalist/loot_tables/entities/tortoise.json").decode().replace("minecraft:turtle_scute", "minecraft:scute")

# --- 7. Hojas persistentes de Terralith: Falling Trees las toma por puestas a mano y no tira el arbol. Vale para terreno nuevo.
z = jar("terralith")
for n in z.namelist():
    if re.match(r"data/terralith/worldgen/\w+_feature/(enchanted/enchanted_oak|flower/lavender/flower|swamp/orchid/small/swamp_special_small)\.json", n):
        F[n] = re.sub(r'("persistent"\s*:\s*)"true"', r'\1"false"', z.read(n).decode())

out = ROOT / "mod/src/main/resources"
shutil.rmtree(out / "data", ignore_errors=True)
for p, c in F.items():
    (out / p).parent.mkdir(parents=True, exist_ok=True)
    (out / p).write_text(c, encoding="utf-8")
# Orden AFTER: el datapack se aplica encima del de cada mod. Opcionales, para poder quitar mods sin romper el arranque.
mods = "epicfight irons_spellbooks create tconstruct tacz buildcraftcore farmersdelight mca mobspells naturalist variantsandventures illagerinvasion mutantmonsters friendsandfoes terralith fallingtrees tiered wom".split()
toml = (out / "META-INF/mods.toml").read_text(encoding="utf-8").split("\n[[dependencies")[0].rstrip() + "\n"
toml += "".join(f'\n[[dependencies.sinergia]]\nmodId="{m}"\nmandatory=false\nversionRange="*"\nordering="AFTER"\nside="BOTH"\n' for m in mods)
(out / "META-INF/mods.toml").write_text(toml, encoding="utf-8")
print(len(F), "archivos de datos")
