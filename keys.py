"""Escribe en client/options.txt los atajos del pack y los ajustes graficos para PC de gama baja.
Falla si un atajo no existe o si dos acciones de juego comparten tecla sin estar permitido."""
import collections, json, re, sys
from pathlib import Path
ROOT = Path(__file__).parent; P = ROOT / "client/options.txt"
K = lambda s: s if s.startswith("key.mouse") else "key.keyboard." + s
KEYS = {
    # Combate cuerpo a cuerpo (Epic Fight): clic izq. ataca, clic der. bloquea, Alt esquiva, Espacio movilidad
    "key.epicfight.dodge": "left.alt", "key.epicfight.lock_on": "g", "key.epicfight.switch_mode": "h", "key.epicfight.skill_gui": "k",
    "key.epicfight.lock_on_shift_freely": "unknown", "key.epicskills.open_skill_tree": "n",
    # Magia (Iron's): V lanza, C rueda, tecla a la izquierda del 1 + rueda del raton cambia de hechizo
    "key.irons_spellbooks.spellbook_cast": "v", "key.irons_spellbooks.spell_wheel": "c", "key.irons_spellbooks.spell_bar_modifier": "grave.accent",
    # Armas de fuego (TaCZ): comparten clic izq./der. porque solo actuan con un arma en la mano
    "key.tacz.reload.desc": "r", "key.tacz.melee.desc": "x", "key.tacz.refit.desc": "z", "key.tacz.fire_select.desc": "y", "key.tacz.crawl.desc": "j",
    "key.tacz.inspect.desc": "period", "key.tacz.interact.desc": "left.bracket", "key.tacz.zoom.desc": "backslash", "key.epicarsenal.holster_toggle": "comma",
    # Inventario y herramientas
    "key.travelersbackpack.inventory": "b", "key.travelersbackpack.cycle_tool": "minus", "key.travelersbackpack.ability": "f10", "key.curios.open.desc": "u", "key.unionlib.open_union_inventory": "unknown",
    "key.tconstruct.leggings_interact": "i", "key.tconstruct.helmet_interact": "semicolon", "create.keyinfo.toolmenu": "right.alt", "create.keyinfo.toolbelt": "right.alt",
    # Voz: Bloq Mayus para hablar, F6 abre su menu (silenciar, grupos, ajustes)
    "key.push_to_talk": "caps.lock", "key.voice_chat": "f6", "key.mute_microphone": "insert", "key.disable_voice_chat": "unknown", "key.hide_icons": "unknown",
    "key.whisper": "unknown", "key.voice_chat_group": "unknown", "key.voice_chat_settings": "unknown", "key.voice_chat_toggle_recording": "unknown", "key.voice_chat_adjust_volumes": "unknown",
    # Panel social del pack en P; camara al hombro
    "key.sinergia.social": "p", "key.socialInteractions": "unknown", "key.shouldersurfing.swap_shoulder": "f4", "key.shouldersurfing.free_look": "key.mouse.4",
    "key.shouldersurfing.adjust_camera_left": "unknown", "key.shouldersurfing.adjust_camera_right": "unknown",
    # Avatar, mapa y menus
    "figura.config.action_wheel_button": "o", "figura.config.popup_button": "f12", "gui.xaero_open_map": "m", "gui.xaero_waypoints_key": "right.bracket",
    "gui.xaero_new_waypoint": "apostrophe", "gui.xaero_enlarge_map": "equal", "gui.xaero_open_settings": "unknown", "gui.xaero_minimap_settings": "unknown",
    "iris.keybind.toggleShaders": "f7", "iris.keybind.shaderPackSelection": "f8", "iris.keybind.reload": "unknown",
    # Quark: sus teclas de serie (K, Z, F12 y R) chocan con Epic Fight, TaCZ y Figura
    "quark.keybind.lock_rotation": "home", "quark.keybind.change_hotbar": "end", "quark.keybind.camera_mode": "unknown", "quark.keybind.variant_selector": "unknown",
    # ParCool: Alt esquiva como en Epic Fight (en modo combate manda el de Epic Fight); X se agacha y se desliza (TaCZ usa la X solo con un arma de fuego en la mano)
    "key.parcool.fast_move": "left.control", "key.parcool.dodge": "left.alt", "key.parcool.breakfall": "left.alt", "key.parcool.horizontal_wall_run": "left.alt",
    "key.parcool.crawl": "x", "key.parcool.hide_in_block": "x", "key.parcool.open_setting_skilltree": "delete", "key.parcool.enable": "unknown",
    # Parties: de serie usa Alt, Inicio y F7, ya ocupadas. Ctrl derecho (mantener) muestra el cursor y el menu del grupo; Intro, el rastreador de companeros
    "key.parties.alt_screen": "right.control", "key.parties.toggle_party_tracker": "enter", "key.parties.position_hud": "unknown", "key.parties.config_screen": "unknown",
    "key.parties.tutorial_next": "unknown", "key.parties.tutorial_prev": "unknown",
    # Aviones: de serie, R baja del avion en pleno vuelo y B abre tambien la mochila
    "key.immersive_aircraft.dismount": "backspace", "key.immersive_aircraft.boost": "left.control",
    # Mekanism: de serie usa N, V, G, J, B, H y la barra invertida, todas ocupadas. Pasan al teclado numerico; Mayus+N describe la maquina, solo en el inventario
    "key.mekanism.mode": "keypad.9", "key.mekanism.head_mode": "keypad.divide", "key.mekanism.chest_mode": "keypad.multiply", "key.mekanism.legs_mode": "keypad.subtract", "key.mekanism.feet_mode": "keypad.decimal",
    "key.mekanism.description": "n:SHIFT", "key.mekanism.module_tweaker": "keypad.enter", "key.mekanism.key_boost": "left.control", "key.mekanism.key_hud": "unknown",
    # Primera persona con cuerpo: de serie, F6 (el menu de voz)
    "key.firstperson.toggle": "keypad.6",
    # 2.7: las habilidades de armas y armaduras nuevas van con Mayus o Ctrl; de serie usan C, V, X, Y, Z, el tabulador y los botones laterales del raton
    "key.invincible.key1": "key.mouse.left", "key.invincible.key2": "key.mouse.right", "key.invincible.key3": "f:SHIFT", "key.invincible.key4": "r:SHIFT",
    "key.epicfight_awaken.skill1": "f:SHIFT", "key.epicfight_awaken.skill2": "r:SHIFT", "key.epicfight_dd.switch_stance": "j:SHIFT", "key.combat_evolution.execution": "key.mouse.right",
    "key.efn.arts": "c:SHIFT", "key.efn.doppelganger": "v:SHIFT", "key.efn.doppelganger_delay": "z:CONTROL", "key.efn.summoned_sword": "g:SHIFT", "key.efn.angel": "left.control", "key.efn.demon": "key.mouse.right", "key.efn.zansetsu_input_switch": "left.control",
    "key.woc_remastered.execute_cataclysmics_skill": "c:SHIFT", "key.woc_remastered.slide_key": "left.control", "key.woc_remastered.walljump_key": "space", "key.woc_remastered.groundslam_key": "z:SHIFT",
    "key.sword_soaring.take_off": "space", "key.sword_soaring.acceleration": "space", "key.sword_soaring.switch_mode": "h:SHIFT", "key.sword_soaring.sword_skill": "key.mouse.right:CONTROL", "key.sword_soaring.sword_back": "r:SHIFT",
    "key.cataclysm.ability": "x:SHIFT", "key.cataclysm.helmet_ability": "c:CONTROL", "key.cataclysm.chestplate_ability": "y:SHIFT", "key.cataclysm.boots_ability": "v:CONTROL",
    "key.toms_storage.open_terminal": "b:SHIFT", "key.create_sa.flying": "space", "key.create_sa.increase_reach": "up:SHIFT", "key.create_sa.decrease_reach": "down:SHIFT",
    "key.createbigcannons.pitch_mode": "y:CONTROL", "key.createrailwaysnavigator.route_overlay_options": "r:CONTROL", "key.endergetic.booflo_slam": "x",
    "key.mca.skin_library": "f9", "key.saveToolbarActivator": "keypad.7", "key.loadToolbarActivator": "keypad.8",
}
OPTS = {"lang": "es_es", "pauseOnLostFocus": "true", "onboardAccessibility": "false", "tutorialStep": "none", "skipMultiplayerWarning": "true", "renderDistance": "6", "simulationDistance": "5",
        "entityDistanceScaling": "0.75", "graphicsMode": "0", "ao": "true", "particles": "1", "maxFps": "120", "enableVsync": "false", "entityShadows": "false",
        "biomeBlendRadius": "0", "mipmapLevels": "1", "renderClouds": '"fast"',
        "resourcePacks": json.dumps(["vanilla", "mod_resources"] + ["file/" + r["file"] for r in json.loads((ROOT / "rp.json").read_text())] + ["file/autistas-ligero.zip", "file/autistas-3d.zip", "file/autistas-crepusculo.zip"]),
        "darkMojangStudiosBackground": "true", "guiScale": "0", "fov": "0.0"}
# Las de SecurityCraft solo actuan mirando por una camara y la de GuideME solo sobre un objeto del inventario.
# Misma tecla a proposito: Create usa una sola para sus dos menus; agacharse/tooltip y salto/movilidad de Epic Fight son complementarios.
# Mayus+F/R/C: cada arma nueva usa solo las suyas, asi que nunca coinciden.
SHARED = {"f:SHIFT", "r:SHIFT", "c:SHIFT", "left.shift", "right.alt", "space", "left.alt", "left.control", "x", "key.mouse.left", "key.mouse.right"}

lines = P.read_text(encoding="utf-8").splitlines(); names = {l.split(":")[0] for l in lines}
if miss := [k for k in KEYS if "key_" + k not in names]: sys.exit(f"no existen: {miss}")
res, use = [], collections.defaultdict(list)
for l in lines:
    n, _, v = l.partition(":")
    if n in OPTS: v = OPTS[n]
    if n[4:] in KEYS: v = K(KEYS[n[4:]])
    res.append(f"{n}:{v}")
    if n.startswith("key_") and not n.startswith(("key_key.jei", "key_key.ponder", "key_key.securitycraft", "key_key.guideme")) and "unknown" not in v: use[v].append(n[4:])
res += [f"{k}:{v}" for k, v in OPTS.items() if k not in names]
bad = {k: v for k, v in use.items() if len(v) > 1 and k.replace("key.keyboard.", "") not in SHARED}
P.write_text("\n".join(res) + "\n", encoding="utf-8")
print("conflictos:", bad or "ninguno"); sys.exit(bool(bad))
