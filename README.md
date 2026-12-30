# Autistas 2.6.1 · Forge 1.20.1 (47.4.29)

Combate de Epic Fight, magia de Iron's Spells, armas de TaCZ, industria con Create, Mekanism y Applied Energistics 2, y aldeas de MCA, conectados entre sí y con interfaz manga.

## Instalar el cliente

`Autistas-Cliente.zip` trae todo: mods, configuración, teclas, resource packs y el instalador de Forge.

1. Extráelo en una carpeta nueva y vacía. No lo mezcles con tu `.minecraft`: cambiaría tus opciones y se juntaría con tus otros mods.
2. Según tu launcher:
   - **Oficial:** abre `forge-1.20.1-47.4.29-installer.jar` (necesita Java) y elige *Install client*. En *Instalaciones*, edita la de Forge 1.20.1 y pon esa carpeta como *Directorio del juego*.
   - **CurseForge, Modrinth, Prism, ATLauncher y similares:** crea una instancia vacía de Forge 1.20.1 (47.4.29) y copia dentro `mods`, `config`, `resourcepacks` y `options.txt`.
   - **Otros:** instala Forge 1.20.1 (47.4.29) y usa la carpeta extraída como directorio del juego.
3. Asigna 5 GB de RAM (con 4 GB va justo).

En Modrinth App o Prism también puedes importar `Autistas-Cliente.mrpack`, que descarga los mods solo.

## Instalar el servidor

Extrae `Autistas-Servidor.zip` en una carpeta nueva y abre `iniciar.bat` (Windows) o `sh iniciar.sh` (Linux). Necesita Java 17.

- Si se cierra con un error, se reinicia solo hasta 5 veces.
- Guarda una copia del mundo cada 3 horas en `simplebackups` (las 6 últimas, 10 GB como máximo).
- Para generar terreno por adelantado y evitar tirones: `chunky radius 1500` y luego `chunky start`.
- Para el chat de voz, abre también el puerto **UDP 24454** en el router o en tu hosting. Se cambia en `config/voicechat/voicechat-server.properties`.
- Cliente y servidor deben usar la misma versión del pack.
- Si traes un mundo de una versión anterior, haz una copia y pon su contenido dentro de `world`, sin borrar `world/datapacks`. Después, para que se apliquen los arreglos:
  - Antes de abrir, copia `defaultconfigs/parcool-server.toml` en `world/serverconfig` y reemplaza el que haya.
  - Con el servidor abierto, escribe en su consola `datapack disable "mod:sinergia"` y luego `datapack enable "mod:sinergia" last`. Solo hace falta una vez.

**Jugadores no premium:** el servidor viene solo para cuentas premium (`online-mode=true`). Si lo abres con `online-mode=false`, cualquiera puede entrar con el nombre de otro, así que usa lista blanca o un mod de contraseñas. El mod de skins ya está puesto: busca la skin por el nombre y nunca cambia la de una cuenta premium. Cada jugador puede elegir otra con `/skin`.

## TPA, regalos y trueques

Con **P** se abre el panel social. También hay comandos:

| Comando | Qué hace |
|---|---|
| `/tpa jugador` · `/tpaaqui jugador` | Pide ir hacia alguien, o que venga a ti |
| `/tpaceptar` · `/tpdenegar` | Responde a la última petición |
| `/regalar jugador` | Abre tu inventario: clic izquierdo regala la pila, clic derecho una unidad |
| `/trueque jugador` | Ventana de intercambio: solo se completa si ambos aceptan |

Las peticiones caducan en 60 s. No hay TPA durante los 10 s siguientes a que te hiera un mob u otro jugador. Si alguien cambia su oferta en un trueque, ambos deben aceptar de nuevo.

## Grupos (party)

Al ir en grupo ves la vida de tus compañeros en pantalla, repartes la experiencia con quien esté a menos de 64 bloques y no os hacéis daño entre vosotros. Caben 5 jugadores.

| Comando | Qué hace |
|---|---|
| `/party invite jugador` | Invita (y crea el grupo si no lo tienes). La invitación caduca en 60 s |
| `/party accept` · `/party decline` | Responde a la invitación |
| `/party leave` · `/party disband` | Salir / disolver el grupo |
| `/party kick jugador` · `/party promote jugador` | Expulsar / ceder el liderazgo |
| `/party friendlyfire on` · `off` | Permitir o no el daño entre compañeros |
| `/party help` | Guía dentro del juego |

`/p` y `/parties` hacen lo mismo que `/party`.

## Teclas

| Tecla | Acción | Mod |
|---|---|---|
| P | Panel social | Autistas |
| Intro | Ver dónde están tus compañeros de grupo | Parties |
| Ctrl der. (mantener) | Cursor y menú para mover o cambiar los marcos del grupo | Parties |
| Clic izq. / der. | Atacar / bloquear (con arma de fuego: disparar / apuntar) | Epic Fight, TaCZ |
| Mantener clic izq. | Habilidad del arma | Epic Fight |
| Alt izq. / Espacio | Esquivar / movilidad | Epic Fight, ParCool |
| Ctrl izq. (mantener) | Correr rápido: saltar obstáculos y nadar más deprisa | ParCool |
| Clic der. (mantener) | Colgarse de un borde o deslizarse por una pared | ParCool |
| Ctrl izq. + X | Deslizarse; X sola, arrastrarse | ParCool |
| Alt izq. en el aire | Correr por la pared, o rodar al caer | ParCool |
| Supr | Ajustes de parkour | ParCool |
| G / H | Fijar objetivo / modo combate o minería | Epic Fight |
| K / N | Habilidades / árbol de habilidades | Epic Fight |
| F5 / F4 | Cambiar de cámara / cambiar de hombro | Shoulder Surfing |
| V / C | Lanzar hechizo / rueda de hechizos | Iron's Spells |
| Tecla a la izq. del 1 + rueda del ratón | Cambiar de hechizo | Iron's Spells |
| R / X | Recargar / golpe con el arma | TaCZ |
| Z / Y | Accesorios / modo de disparo | TaCZ |
| J / . / [ / \ | Tumbarse / inspeccionar / interactuar / zoom | TaCZ |
| , | Guardar el arma de fuego | Epic Arsenal |
| Espacio / agacharse sobre un elevador | Subir / bajar al siguiente elevador (hasta 384 bloques) | Elevator |
| Retroceso / Ctrl izq. | Bajar del avión / acelerón con cohetes | Immersive Aircraft |
| Agacharse + clic der. (manos vacías) | Levantar cofres y animales | Carry On |
| 6 del teclado numérico | Ver o no tu cuerpo en primera persona | First-person Model |
| 9 del teclado numérico | Cambiar de modo la herramienta de Mekanism | Mekanism |
| G (mantener, sobre un objeto del inventario) | Abrir su guía | Applied Energistics 2 |
| Fin / Inicio | Cambiar de barra rápida / fijar la rotación de los bloques | Quark |
| B / U | Mochila / accesorios | Traveler's Backpack, Curios |
| − / F10 | Cambiar herramienta / habilidad de la mochila | Traveler's Backpack |
| Bloq Mayús (mantener) | Hablar por voz | Simple Voice Chat |
| F6 / Insert | Menú de voz: micrófono, volumen y grupos / silenciarte | Simple Voice Chat |
| Alt der. | Menú de herramientas | Create |
| I / ; | Habilidad de pantalón / casco | Tinkers' Construct |
| O / F12 | Rueda de acciones / opciones de avatar | Figura |
| M / ' / ] / = | Mapa / nuevo punto / lista de puntos / ampliar minimapa | Xaero |
| F7 / F8 | Activar / elegir shaders | Oculus |

Los símbolos son los del teclado en inglés; en uno en español cambia lo impreso, no la posición.

## Cómo se conectan los mods

- Las invocaciones de Iron's Spells y los humanoides de Variants & Ventures e Illager Invasion pelean con animaciones de Epic Fight.
- Zombis, esqueletos, brujas, illagers, piglins y las variantes nuevas pueden lanzar hechizos de Iron's Spells.
- Improved Mobs reparte armas de Epic Fight a los mobs, mejores según sube la dificultad.
- Los cuchillos de Farmer's Delight y las armas de Iron's Spells tienen estilos de Epic Fight.
- Con la espada, la cuchilla, las hachas, los martillos y la guadaña de Tinkers se puede bloquear, sin la mejora *Blocking*.
- Create fabrica munición de TaCZ, esencia arcana y engranajes de BuildCraft. La fundición de Tinkers acepta esos engranajes.
- Los aldeanos de MCA aprecian como regalo la magia (bibliotecarios y clérigos) y las armas de Epic Fight (guardias).

- Falling Trees tira también los árboles de Terralith y los de slime de Tinkers, incluidos baobabs y árboles gigantes.
- Reforged (Tiered) da una cualidad al azar a armas, herramientas, arcos, escudos y armaduras, también a las de Epic Fight, Weapons of Miracles, Iron's Spells, Farmer's Delight y Create. Para cambiarla, ponla en un yunque junto a su martillo (de armero, de herramientas o de armas): sale otra al azar, aunque el objeto esté gastado. El martillo se fabrica con 2 bloques de hierro, 2 palos y cuero, pedernal u oro, y también lo venden los aldeanos herreros.
- ParCool usa las animaciones de Epic Fight en modo combate (H). En ese modo, Alt esquiva con Epic Fight. Todos los movimientos están disponibles desde el principio, sin comprarlos con niveles.
- Create: New Age añade electricidad a Create y funciona junto a Create Crafts & Additions.
- Create: Power Grid simula una red eléctrica de verdad: voltaje, corriente, pérdidas, generadores, transformadores, cables y circuitos. Power Chip encapsula esos circuitos en un chip, Diesel Generators añade motores y refinado de petróleo, y Pantographs & Wires, catenarias y pantógrafos para los trenes. Dentro del juego, mantén W sobre un objeto para ver cómo se usa.
- **Energía FE:** Mekanism, Powah, Flux Networks, Applied Energistics 2, Create Crafts & Additions, Create: New Age y el inversor de Power Grid usan la misma energía (Forge Energy) y se conectan entre sí. Flux Networks la lleva sin cables, incluso a otra dimensión.
- **Menas enteras:** al romper una mena con un pico cae toda la veta, también las de Mekanism, Powah, Create, New Age, Tinkers e Iron's Spells. Tarda más y gasta más pico cuanto mayor sea. Agáchate para romper solo un bloque. Se ajusta en `config/serilum/oreharvester.json`.
- En primera persona ves tu cuerpo, también con las animaciones de Epic Fight y con avatares de Figura (la cabeza del avatar se oculta para no tapar la vista). Con un arma de fuego se usan las manos de TaCZ.
- SecurityCraft añade puertas con clave, cámaras, láseres y bloques reforzados. Sus bloques reforzados solo los rompe su dueño.
- Los animales repetidos entre Alex's Mobs y Naturalist están unificados.
- `autistas-3d.zip` da volumen a las herramientas de Tinkers, con sus materiales, y a unos 2500 objetos de otros mods. Con él, las mejoras de Tinkers no se dibujan sobre la herramienta: míralas en su descripción. Si prefieres el estilo plano, quita ese paquete en *Opciones → Paquetes de recursos*.
- En el servidor, el bambú se quema en el horno y da carbón vegetal, 1 carne podrida se convierte en 2 de cuero y 1 lana en 9 hilos. Para volver a hacer lana hacen falta 9 hilos, no 4: si no, saldría hilo infinito (datapacks en `world/datapacks`).
- Al morir, tus cosas quedan en una tumba (Corail Tombstone). Reapareces con una llave que te guía hasta ella.

## Avisos normales

- Los «árboles» de hueso o piedra luminosa de Terralith y Nullscape no caen: no son de madera, y activarlos tiraría construcciones hechas con esos bloques.
- La intro y el menú muestran tu skin. Si no tienes cuenta premium, se busca por tu nombre en Mojang. La pose y el arma cambian en cada arranque.
- La primera vez que abras el menú de voz (F6), te pedirá elegir y activar el micrófono.
- Al entrar a un mundo, Minecraft avisa de «ajustes experimentales». Es por los mods de terreno.
- En el log salen recetas `epicfighttinkercompat:...` que fallan: son para mods opcionales que el pack no trae.
- También sale `Datapack animation reading failed` de `efiscompat` y `wom`: no cierra el juego.
- La intro se quita con `intro = false` en `config/sinergia-client.toml`.
- Las menas nuevas (Mekanism, Powah) y los meteoritos de Applied Energistics 2 solo aparecen en terreno que nadie haya visitado.
- Si al entrar sale `Unexpected custom data from client`, has abierto un perfil de Forge sin los mods del pack: ábrelo desde la instancia de Autistas.
- `autistas-arreglos` evita que el yunque cierre el juego con objetos de Reforged y que se pierdan las habilidades de Epic Fight al cambiar de dimensión, y une First-person Model, Epic Fight y Figura. No lo quites.
- Si un avatar de Figura te sigue tapando la vista, su cabeza no se llama `Head` en Blockbench: renombra ese grupo.
- No subas Reforged a la 1.1.0: su librería UnionLib 13 cierra el servidor con este pack.
- No subas Epic Fight por encima de 20.15.4: el puente de armaduras de Iron's Spells no lo admite. El de ParCool pide la 20.15.5, pero funciona con la 20.15.4: `autistas-versiones` se lo indica a Forge.
- No añadas Valkyrien Skies ni Clockwork: chocan con Radium al abrir el mundo, y un bloque de Clockwork impide guardarlo. Create Aeronautics solo existe para NeoForge 1.21.1.
- Create: Electro Energetics tampoco existe para Forge 1.20.1; en su lugar va Power Grid. No añadas Power Grid - LEDs 0.1.0: cierra los servidores dedicados.
- En el log del servidor salen `Native backend failed to load` y `An error occurred building event handler` de Power Grid: no afectan.
- No actives `enable_sky_angle_caching_in_worldrenderer` en `config/badoptimizations.txt`: choca con Citadel, la librería de Alex's Mobs.

## Modificar el pack

`mods.txt` es la lista de mods; `mod/` es el código de TPA, regalos, trueques, intro y menú.

```
python resolve.py      # agrega o quita mods sin tocar las versiones ya probadas (--actualizar las sube todas)
python fetch.py        # descarga y revisa dependencias
python packs.py        # resource packs
sh construir.sh        # arte, interfaz manga, datapack y mods propios
python sinergia.py     # mete el datapack en el mod propio sin recompilarlo (sin Gradle)
python guardia.py      # solo el mini mod de guardia con Tinkers (guardia/)
python versiones.py    # solo el que permite ParCool con Epic Fight 20.15.4 (versiones/)
python arreglos.py     # solo el que evita el cierre del yunque y conserva las habilidades de Epic Fight (arreglos/)
python tresd.py        # solo el resource pack 3D, a partir de las texturas de cada mod
python package.py      # zips en entrega/
sh gradle.sh runGameTestServer   # pruebas de regalos y trueques
```

`package.py` necesita la carpeta `server/` con Forge instalado (`java -jar forge-1.20.1-47.4.29-installer.jar --installServer server`). Los datapacks del servidor están al final de `package.py`. `patches/PatchEfmca.java` corrige el puente MCA + Epic Fight para servidores dedicados.

Cada mod y resource pack pertenece a su autor y conserva su licencia. Varios no permiten redistribuirlos: no publiques los zips sin revisarlas.
