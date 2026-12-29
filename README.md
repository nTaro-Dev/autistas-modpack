# Autistas 2.3 · Forge 1.20.1 (47.4.29)

Combate de Epic Fight, magia de Iron's Spells, armas de TaCZ, industria con Create y aldeas de MCA, conectados entre sí y con interfaz manga.

## Novedades de la 2.3

Si ya tienes la 2.2, añade estos mods a tu carpeta `mods`. **Sin ellos no se puede entrar a un servidor con la 2.3.**

| Mod | Versión | Dónde |
|---|---|---|
| [Iron Chests](https://modrinth.com/mod/iron-chests) | 1.20.1-14.4.4 | Cliente y servidor |
| [Double Iron Chests](https://www.curseforge.com/minecraft/mc-mods/double-iron-chests/files/8829694) | 1.20.1-1.1.6 | Cliente y servidor |
| [Carry On](https://modrinth.com/mod/carry-on) | 2.1.6 | Cliente y servidor |
| [Iron Furnaces](https://modrinth.com/mod/iron-furnaces) | 4.1.6 | Cliente y servidor |
| [Quark](https://modrinth.com/mod/quark) y [Zeta](https://modrinth.com/mod/zeta) | 4.0-462 y 1.0-31 | Cliente y servidor |
| Autistas: guardia con Tinkers (`guardia.py`) | 1.0.0 | Cliente y servidor |
| [ServerCore](https://modrinth.com/mod/servercore) | 1.5.2 | Solo servidor |

- **Double Iron Chests se baja aparte**, desde su página: su autor no permite incluirlo en otros paquetes.
- **Bloquear con Tinkers:** espada, cuchilla, hachas, martillos y guadaña ya usan la guardia de Epic Fight. Antes, el puente entre los dos mods la reservaba a herramientas con la mejora *Blocking*. Las que usan el clic derecho para otra cosa (jabalina, shuriken, swasher) siguen igual.
- **Dos datapacks en el servidor:** el bambú se quema en el horno y da carbón vegetal, y 1 carne podrida se convierte en 2 de cuero.

## Instalar el cliente

`Autistas-Cliente.zip` trae todo: mods, configuración, teclas, resource packs y el instalador de Forge.

1. Extráelo en una carpeta nueva y vacía. No lo mezcles con tu `.minecraft`: cambiaría tus opciones y se juntaría con tus otros mods.
2. Según tu launcher:
   - **Oficial:** abre `forge-1.20.1-47.4.29-installer.jar` (necesita Java) y elige *Install client*. En *Instalaciones*, edita la de Forge 1.20.1 y pon esa carpeta como *Directorio del juego*.
   - **CurseForge, Modrinth, Prism, ATLauncher y similares:** crea una instancia vacía de Forge 1.20.1 (47.4.29) y copia dentro `mods`, `config`, `resourcepacks` y `options.txt`.
   - **Otros:** instala Forge 1.20.1 (47.4.29) y usa la carpeta extraída como directorio del juego.
3. Asigna 4 GB de RAM.

En Modrinth App o Prism también puedes importar `Autistas-Cliente.mrpack`, que descarga los mods solo.

## Instalar el servidor

Extrae `Autistas-Servidor.zip` en una carpeta nueva y abre `iniciar.bat` (Windows) o `sh iniciar.sh` (Linux). Necesita Java 17.

- Si se cierra con un error, se reinicia solo hasta 5 veces.
- Guarda una copia del mundo cada 3 horas en `simplebackups` (las 6 últimas, 10 GB como máximo).
- Para generar terreno por adelantado y evitar tirones: `chunky radius 1500` y luego `chunky start`.
- Para el chat de voz, abre también el puerto **UDP 24454** en el router o en tu hosting. Se cambia en `config/voicechat/voicechat-server.properties`.
- Cliente y servidor deben usar la misma versión del pack.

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

## Teclas

| Tecla | Acción | Mod |
|---|---|---|
| P | Panel social | Autistas |
| Clic izq. / der. | Atacar / bloquear (con arma de fuego: disparar / apuntar) | Epic Fight, TaCZ |
| Mantener clic izq. | Habilidad del arma | Epic Fight |
| Alt izq. / Espacio | Esquivar / movilidad | Epic Fight |
| G / H | Fijar objetivo / modo combate o minería | Epic Fight |
| K / N | Habilidades / árbol de habilidades | Epic Fight |
| F5 / F4 | Cambiar de cámara / cambiar de hombro | Shoulder Surfing |
| V / C | Lanzar hechizo / rueda de hechizos | Iron's Spells |
| Tecla a la izq. del 1 + rueda del ratón | Cambiar de hechizo | Iron's Spells |
| R / X | Recargar / golpe con el arma | TaCZ |
| Z / Y | Accesorios / modo de disparo | TaCZ |
| J / . / [ / \ | Tumbarse / inspeccionar / interactuar / zoom | TaCZ |
| , | Guardar el arma de fuego | Epic Arsenal |
| Agacharse + clic der. (manos vacías) | Levantar cofres y animales | Carry On |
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
- Create fabrica munición de TaCZ, esencia arcana y engranajes de BuildCraft. La fundición de Tinkers acepta esos engranajes.
- Los aldeanos de MCA aprecian como regalo la magia (bibliotecarios y clérigos) y las armas de Epic Fight (guardias).

- Falling Trees tira también los árboles de Terralith y los de slime de Tinkers, incluidos baobabs y árboles gigantes.
- Reforged (Tiered) da una cualidad al azar a armas, herramientas, arcos, escudos y armaduras, también a las de Epic Fight, Weapons of Miracles, Iron's Spells, Farmer's Delight y Create. Para cambiarla, usa en un yunque el martillo que venden los aldeanos herreros.
- Al morir, tus cosas quedan en una tumba (Corail Tombstone). Reapareces con una llave que te guía hasta ella.

## Avisos normales

- Los «árboles» de hueso o piedra luminosa de Terralith y Nullscape no caen: no son de madera, y activarlos tiraría construcciones hechas con esos bloques.
- La intro y el menú muestran tu skin. Si no tienes cuenta premium, se busca por tu nombre en Mojang. La pose y el arma cambian en cada arranque.
- La primera vez que abras el menú de voz (F6), te pedirá elegir y activar el micrófono.
- Al entrar a un mundo, Minecraft avisa de «ajustes experimentales». Es por los mods de terreno.
- En el log salen recetas `epicfighttinkercompat:...` que fallan: son para mods opcionales que el pack no trae.
- También sale `Datapack animation reading failed` de `efiscompat` y `wom`: no cierra el juego.
- La intro se quita con `intro = false` en `config/sinergia-client.toml`.
- No subas Reforged a la 1.1.0: su librería UnionLib 13 cierra el servidor con este pack.
- No subas Epic Fight por encima de 20.15.4: el puente de armaduras de Iron's Spells no lo admite.

## Modificar el pack

`mods.txt` es la lista de mods; `mod/` es el código de TPA, regalos, trueques, intro y menú.

```
python resolve.py      # agrega o quita mods sin tocar las versiones ya probadas (--actualizar las sube todas)
python fetch.py        # descarga y revisa dependencias
python packs.py        # resource packs
sh construir.sh        # arte, interfaz manga, datapack y mods propios
python guardia.py      # solo el mini mod de guardia con Tinkers (guardia/)
python package.py      # zips en entrega/
sh gradle.sh runGameTestServer   # pruebas de regalos y trueques
```

`package.py` necesita la carpeta `server/` con Forge instalado (`java -jar forge-1.20.1-47.4.29-installer.jar --installServer server`). Los datapacks del servidor están al final de `package.py`. `patches/PatchEfmca.java` corrige el puente MCA + Epic Fight para servidores dedicados.

Cada mod y resource pack pertenece a su autor y conserva su licencia. Varios no permiten redistribuirlos: no publiques los zips sin revisarlas.
