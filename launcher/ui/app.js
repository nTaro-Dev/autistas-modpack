const { invoke } = window.__TAURI__.core, { listen } = window.__TAURI__.event, ventana = window.__TAURI__.window.getCurrentWindow();
const $ = (id) => document.getElementById(id);
const E = { inicio: null, nov: null, sinRed: "", ocupado: null, jugando: false, oficial: false, viendo: "novedades" };

const mb = (b) => (b >= 1e9 ? (b / 1e9).toFixed(1).replace(".", ",") + " GB" : Math.round(b / 1e6) + " MB");
const crear = (etiqueta, texto, clase) => Object.assign(document.createElement(etiqueta), { textContent: texto ?? "", className: clase ?? "" });
const abrir = (que) => invoke("abrir", { que }).catch(gritar);

// ---------- Mensajes
function gritar(texto, accion) {
  $("error-texto").textContent = String(texto);
  $("error-accion").hidden = !accion;
  if (accion) { $("error-accion").textContent = accion[0]; $("error-accion").onclick = accion[1]; }
  $("error").hidden = false;
}
const callar = () => ($("error").hidden = true);

// ---------- Botón principal: una sola acción posible en cada momento
const directo = () => E.inicio.permite_entrar && !E.inicio.ajustes.usar_oficial;
const hayNueva = () => E.nov && E.inicio.instalado && E.nov.pack.huella !== E.inicio.instalado.huella;

function pintar() {
  const { instalado } = E.inicio, b = $("principal"), s = $("secundario");
  let texto, accion, estado = "", detalle = "", extra = null, clase = "";
  if (E.jugando) [texto, estado] = ["Jugando", "Minecraft está abierto."];
  else if (E.ocupado) {
    [texto, accion, clase] = ["Cancelar", cancelar, "cancelar"];
    estado = E.ocupado.fase; detalle = E.ocupado.detalle;
  } else if (!instalado) {
    if (E.nov) [texto, accion, estado, detalle] = ["Instalar", () => trabajar("actualizar"), `Versión ${E.nov.pack.etiqueta.replace(/^v/, "")}`, `La primera vez baja alrededor de ${directo() ? "1,2 GB" : "600 MB"}. Después, solo lo que cambie.`];
    else if (E.sinRed) [texto, accion, estado, detalle] = ["Reintentar", buscar, "No se pudo consultar GitHub.", E.sinRed];
    else [texto, estado] = ["…", "Buscando el modpack"];
  } else if (hayNueva()) {
    [texto, accion, estado] = ["Actualizar", () => trabajar("actualizar"), `${instalado.version} → ${E.nov.pack.etiqueta.replace(/^v/, "")}`];
    detalle = "Solo se baja lo que cambió. Tus mundos y ajustes se quedan.";
    extra = [`Jugar con la ${instalado.version}`, jugar];
  } else {
    [texto, accion] = ["Jugar", jugar];
    estado = `Versión ${instalado.version}` + (E.nov ? ", al día" : "");
    if (E.oficial) [estado, detalle] = ["Launcher oficial abierto", "Elige la instalación «Autistas» y pulsa Jugar. Si no aparece, cierra ese launcher y vuelve a pulsar el botón de arriba."];
    else detalle = E.sinRed ? "Sin conexión con GitHub: no se sabe si hay una versión nueva." : directo() ? "" : "Se abre con el launcher oficial de Minecraft.";
  }
  if (accion === jugar && directo() && !E.inicio.cuenta) [texto, accion, detalle, extra] = ["Entrar", entrar, "Inicia sesión con tu cuenta de Microsoft para jugar.", null];
  b.firstElementChild.textContent = texto;
  b.className = `principal ${clase} ${texto.length > 8 ? "largo" : ""}`;
  b.disabled = !accion; b.onclick = accion;
  $("estado").textContent = estado; $("detalle").textContent = detalle;
  s.hidden = !extra;
  if (extra) { s.textContent = extra[0]; s.onclick = extra[1]; }
  $("reparar").disabled = !instalado || !!E.ocupado || E.jugando;
  // El corte rojo es la barra de progreso.
  const corte = document.querySelector(".corte"), medible = E.ocupado?.total > 0;
  corte.classList.toggle("llenando", !!E.ocupado); corte.classList.toggle("quieto", !!E.ocupado && !medible);
  $("tinta").style.height = medible ? `${(E.ocupado.hecho / E.ocupado.total) * 100}%` : "";
}

let medida = null;
listen("progreso", ({ payload: p }) => {
  if (!E.ocupado) return;
  const ahora = performance.now();
  if (!medida || medida.fase !== p.fase) medida = { fase: p.fase, t: ahora, hecho: p.hecho, v: 0 };
  else if (ahora - medida.t > 1000) {
    const v = Math.max(0, (p.hecho - medida.hecho) / ((ahora - medida.t) / 1000));
    medida = { fase: p.fase, t: ahora, hecho: p.hecho, v: medida.v ? medida.v * 0.6 + v * 0.4 : v };
  }
  const detalle = p.total ? `${mb(p.hecho)} de ${mb(p.total)}` + (medida.v > 1e5 ? `, ${(medida.v / 1e6).toFixed(1).replace(".", ",")} MB/s` : "") : p.detalle;
  E.ocupado = { ...p, detalle };
  pintar();
});

async function trabajar(accion) {
  callar();
  medida = null; E.oficial = false; E.ocupado = { fase: "Preparando", detalle: "", total: 0 };
  pintar();
  try {
    const r = await invoke("trabajar", { accion });
    if (r?.resumen) {
      const primera = !E.inicio.instalado;
      E.inicio.instalado = r.instalado;
      contar(r.resumen, accion, primera);
    }
  } catch (e) {
    if (String(e).startsWith("La sesión caducó")) { E.inicio.cuenta = null; pintarCuenta(); }
    gritar(e, accion === "reparar" || String(e).startsWith("La sesión") ? null : ["Intentar de nuevo", () => trabajar(accion)]);
  }
  E.ocupado = null;
  pintar(); pintarPropios();
}
const jugar = () => trabajar("jugar");
const cancelar = () => invoke("cancelar");

/** Qué cambió, con los nombres de los mods. */
function contar(r, accion, primera) {
  const caja = $("cambios");
  caja.replaceChildren(crear("h2", primera ? "Modpack instalado" : accion === "reparar" ? "Instalación reparada" : `Actualizado a la ${r.version}`));
  const limpio = (n) => n.replace(/\.(jar|zip)$/, "");
  const linea = (titulo, v) => {
    if (!v.length) return;
    const p = crear("p");
    p.append(crear("b", `${titulo}: `), v.map(limpio).join(", "));
    caja.append(p);
  };
  if (primera) caja.append(crear("p", `${r.nuevos.length} mods y resource packs. La próxima actualización solo bajará lo que cambie.`));
  else {
    linea("Nuevos", r.nuevos); linea("Actualizados", r.actualizados); linea("Quitados", r.quitados);
    if (caja.children.length === 1) caja.append(crear("p", accion === "reparar" ? "Todos los archivos están completos." : "Cambiaron solo ajustes del pack."));
  }
  if (r.respaldados.length) {
    const p = crear("p", "El pack cambió archivos que tú habías modificado. "), b = crear("button", "Ver tus copias", "enlace");
    b.onclick = () => abrir("respaldos");
    p.append(b); caja.append(p);
  }
  caja.hidden = false;
  ver("novedades");
}

listen("juego", ({ payload: j }) => {
  E.jugando = j.estado === "abierto"; E.oficial = j.estado === "oficial";
  if (j.estado === "cerrado" && !j.bien) gritar(`El juego se cerró con un error. ${j.causa}`.trim(), j.informe ? ["Ver el informe", () => abrir("informe")] : ["Ver los registros", () => abrir("registros")]);
  pintar();
});

// ---------- Novedades
/** Markdown de las notas de GitHub: se construye con nodos, así que nada del texto se ejecuta. */
function marcado(texto, destino) {
  const enLinea = (t, padre) => {
    const patron = /\*\*(.+?)\*\*|`([^`]+)`|\*([^*\s][^*]*)\*|\[([^\]]+)\]\((https:[^)\s]+)\)/;
    for (let m; (m = patron.exec(t)); t = t.slice(m.index + m[0].length)) {
      padre.append(t.slice(0, m.index));
      const hijo = crear(m[1] ? "strong" : m[2] ? "code" : m[3] ? "em" : "button");
      if (m[2]) hijo.textContent = m[2];
      else if (m[4]) { hijo.className = "enlace"; hijo.textContent = m[4]; const url = m[5]; hijo.onclick = () => abrir(url); }
      else enLinea(m[1] || m[3], hijo);
      padre.append(hijo);
    }
    padre.append(t);
  };
  destino.replaceChildren();
  for (const bloque of texto.replace(/\r/g, "").split(/\n\s*\n/)) {
    let lista = null, parrafo = null;
    for (const l of bloque.split("\n").filter((l) => l.trim())) {
      const punto = /^\s*[-*] (.*)/.exec(l), titulo = /^#+ (.*)/.exec(l);
      if (punto) { if (!lista) destino.append((lista = crear("ul"))); const li = crear("li"); enLinea(punto[1], li); lista.append(li); parrafo = null; }
      else if (titulo) { const h = crear("h3"); enLinea(titulo[1], h); destino.append(h); lista = parrafo = null; }
      else { if (parrafo) parrafo.append(document.createElement("br")); else destino.append((parrafo = crear("p"))); enLinea(l, parrafo); lista = null; }
    }
  }
}

async function buscar() {
  E.sinRed = "";
  pintar();
  try {
    E.nov = await invoke("buscar");
    const { pack, launcher } = E.nov;
    $("titulo").textContent = pack.nombre;
    $("fecha").textContent = pack.fecha ? new Date(pack.fecha).toLocaleDateString("es", { day: "numeric", month: "long", year: "numeric" }) : "";
    marcado(pack.notas, $("notas"));
    $("launcher-nuevo").hidden = !launcher;
    if (launcher) { $("launcher-nuevo").textContent = `Hay un launcher nuevo, el ${launcher[0]}. Descargarlo`; $("launcher-nuevo").onclick = () => abrir(launcher[1]); }
  } catch (e) {
    E.sinRed = String(e);
    if (!$("notas").children.length) marcado("No se pudieron cargar las novedades. Revisa tu conexión.", $("notas"));
  }
  pintar();
}

// ---------- Cuenta
async function entrar() {
  callar();
  try {
    const { codigo, pagina } = await invoke("entrar");
    $("codigo").textContent = codigo;
    $("copiar").onclick = async () => { await navigator.clipboard.writeText(codigo).catch(() => {}); abrir(pagina); };
    ver("entrar");
  } catch (e) { gritar(e); }
}
listen("cuenta", ({ payload: r }) => {
  if (r.cuenta) E.inicio.cuenta = r.cuenta; else gritar(r.error);
  if (E.viendo === "entrar") ver("novedades");
  pintarCuenta(); pintar();
});

function pintarCuenta() {
  const { cuenta, permite_entrar } = E.inicio, z = $("cuenta");
  $("zona-cuenta").hidden = $("zona-jugar").hidden = !permite_entrar;
  z.replaceChildren();
  const b = crear("button", cuenta ? "Cerrar sesión" : "Iniciar sesión con Microsoft", cuenta ? "enlace" : "boton");
  b.onclick = cuenta ? async () => { await invoke("salir"); E.inicio.cuenta = null; pintarCuenta(); pintar(); } : entrar;
  if (cuenta) {
    if (cuenta.piel) { const c = crear("div", "", "cara"); c.style.backgroundImage = `url("${cuenta.piel}"), url("${cuenta.piel}")`; z.append(c); }
    z.append(crear("b", cuenta.nombre));
  }
  z.append(b);
}

// ---------- Ajustes
function ver(vista) {
  E.viendo = vista;
  for (const v of ["novedades", "ajustes", "entrar"]) $(`v-${v}`).hidden = v !== vista;
  document.querySelectorAll(".pestana").forEach((p) => p.setAttribute("aria-pressed", p.dataset.vista === vista));
}
function pintarPropios() {
  const n = E.inicio.instalado?.propios?.length ?? 0;
  $("propios").textContent = n ? `Añadiste ${n === 1 ? "un mod tuyo" : `${n} mods tuyos`}: las actualizaciones no ${n === 1 ? "lo" : "los"} tocan.` : "Los mods que añadas tú se conservan al actualizar.";
}
function pintarRam() {
  const v = +$("ram").value;
  $("ram-valor").textContent = `${(v / 1024).toFixed(1).replace(".0", "").replace(".", ",")} GB`;
  $("ram-nota").textContent = v < 4096 ? "Con menos de 4 GB el pack puede cerrarse." : v > 8192 ? "Más de 8 GB rara vez ayuda." : "4 GB bastan. Sube a 6 si juegas con shaders.";
}
function guardar() {
  Object.assign(E.inicio.ajustes, { ram_mb: +$("ram").value, ocultar: $("ocultar").checked, usar_oficial: $("oficial").checked });
  $("ocultar").disabled = $("oficial").checked; // El launcher oficial se encarga de su propia ventana.
  invoke("guardar_ajustes", { ajustes: E.inicio.ajustes }).catch(gritar);
  pintar();
}

(async () => {
  E.inicio = await invoke("inicio");
  const { ajustes, ram_min, ram_max, launcher, jugando } = E.inicio;
  E.jugando = jugando;
  Object.assign($("ram"), { min: ram_min, max: ram_max, value: ajustes.ram_mb });
  $("ocultar").checked = ajustes.ocultar; $("oficial").checked = $("ocultar").disabled = ajustes.usar_oficial; $("version").textContent = launcher;
  $("ram").oninput = pintarRam;
  for (const id of ["ram", "ocultar", "oficial"]) $(id).onchange = guardar;
  $("reparar").onclick = () => trabajar("reparar");
  $("no-entrar").onclick = () => { invoke("salir"); ver("novedades"); };
  $("minimizar").onclick = () => ventana.minimize(); $("cerrar").onclick = () => ventana.close();
  document.querySelectorAll("[data-abrir]").forEach((b) => (b.onclick = () => abrir(b.dataset.abrir)));
  document.querySelectorAll(".pestana").forEach((p) => (p.onclick = () => ver(p.dataset.vista)));
  addEventListener("contextmenu", (e) => e.preventDefault());
  pintarRam(); pintarCuenta(); pintarPropios(); pintar();
  buscar();
})();
