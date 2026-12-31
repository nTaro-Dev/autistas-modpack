# Autistas 2.3 · Forge 1.20.1 (47.4.29)

Combate de Epic Fight, magia de Iron's Spells, armas de TaCZ, industria con Create y aldeas de MCA, conectados entre sí y con interfaz manga.

## Launcher (lo más fácil)

`Autistas-Launcher.exe` instala el modpack y lo mantiene al día: en cada actualización baja solo los mods que cambiaron. Es un solo archivo de unos 4 MB, sin instalación. Está en las [releases](https://github.com/nTaro-Dev/autistas-modpack/releases) que empiezan por «Launcher».

1. Ábrelo. Si Windows avisa de que no conoce la aplicación, pulsa *Más información* y *Ejecutar de todas formas*: el programa no está firmado.
2. Pulsa **Entrar** e inicia sesión con Microsoft. Si la cuenta no tiene Minecraft: Java Edition, el botón cambia a **Comprar** y lleva a la página oficial.
3. Pulsa **Instalar** y después **Jugar**. Trae su propio Java y Forge, y no necesita el launcher oficial de Minecraft. Si Mojang rechaza el inicio de sesión del launcher, el juego se abre con el oficial y se vuelve a intentar a las 12 horas.

- Tus mundos, capturas, teclas y los mods que añadas tú se conservan al actualizar.
- Si el pack cambia una configuración que tú también habías cambiado, se instala la del pack y la tuya queda en *Ajustes → Respaldos*.
- Todo vive en `%APPDATA%\AutistasLauncher`, separado de tu `.minecraft`. Para desinstalarlo, borra esa carpeta (guarda antes `juego\saves` si quieres tus mundos) y el `.exe`.
- Para traer un mundo que ya tenías, copia su carpeta a `saves` (*Ajustes → Juego*).
- Sin internet puedes jugar en tus mundos con la última cuenta comprobada.

## Instalar el cliente a mano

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
- Si traes un mundo de una versión anterior, haz una copia y pon su contenido dentro de `world`, sin borrar `world/datapacks`.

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
- Reforged (Tiered) da una cualidad al azar a armas, herramientas, arcos, escudos y armaduras, también a las de Epic Fight, Weapons of Miracles, Iron's Spells, Farmer's Delight y Create. Para cambiarla, usa en un yunque el martillo que venden los aldeanos herreros.
- En el servidor, el bambú se quema en el horno y da carbón vegetal, y 1 carne podrida se convierte en 2 de cuero (datapacks en `world/datapacks`).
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

## Desarrollar el launcher

Está en `launcher/`, todo en Rust: `nucleo/` comprueba la cuenta, actualiza, instala y arranca; `app/` es la ventana. La dibuja el propio programa en memoria, sin navegador ni GPU, para gastar la mínima RAM.

```
cd launcher
cargo test --workspace --lib --bins             # pruebas rápidas, sin internet
cargo build --release -p autistas-launcher      # el ejecutable queda en target/release
AUTISTAS_CAPTURAS=/tmp cargo test -p autistas-launcher capturas   # todas las pantallas en PNG
```

**Inicio de sesión.** Mojang exige aprobar cada launcher, y este ya lo está (*Autiss Launcher* en Azure). Su identificador, que no es un secreto, está en `launcher/aplicacion-azure.txt`. En *Authentication* tiene registrada la dirección `http://localhost` (*Mobile and desktop applications*), a la que vuelve el navegador al terminar; el método de código de dispositivo no sirve, porque Microsoft lo rechaza con «first party application». No borres esa aplicación ni la cambies por otra: habría que pedir la aprobación de nuevo en <https://aka.ms/mce-reviewappid>.

**Publicar una versión del modpack:** nada nuevo. El launcher lee la release más reciente que tenga un `.mrpack`, así que basta con subir el de `package.py` como hasta ahora. Las marcadas como *pre-release* se ignoran: sirven para probar.

**Publicar una versión del launcher:** sube `version` en `launcher/Cargo.toml` y empuja la etiqueta `launcher-vX.Y.Z` con el mismo número, o créala en GitHub con *Draft a new release* marcando *pre-release*. GitHub lo compila, lo prueba y publica el `.exe`. Quien tenga uno anterior verá el aviso dentro del launcher y lo actualiza con un clic (desde la 1.0.0 hay que descargarlo a mano una última vez).

Cada mod y resource pack pertenece a su autor y conserva su licencia. Varios no permiten redistribuirlos: no publiques los zips sin revisarlas.
