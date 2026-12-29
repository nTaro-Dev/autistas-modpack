// Dibuja el fondo del menú del juego (luna, montañas, líneas de velocidad y trama) a la resolución real de la pantalla:
// una imagen reescalada haría aguas con la trama de puntos.
(() => {
  const lienzo = document.getElementById("escena"), c = lienzo.getContext("2d");
  const TINTA = "#0b0b0e", PAPEL = "#f2efe6";
  // Azar con semilla: el dibujo es el mismo siempre.
  const azar = (s) => () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296);

  function trama(x0, y0, x1, y1, paso, color, nivel) {
    c.fillStyle = color;
    c.beginPath();
    for (let j = 0, y = y0; y < y1; y += paso / 2, j++)
      for (let x = x0 + (j % 2) * paso / 2; x < x1; x += paso) {
        const r = Math.sqrt(Math.max(0, Math.min(1, nivel(x, y)))) * paso * 0.52;
        if (r > 0.25) { c.moveTo(x + r, y); c.arc(x, y, r, 0, 7); }
      }
    c.fill();
  }

  function montes(puntos, relleno, linea, w, h) {
    c.beginPath();
    puntos.forEach(([x, y], i) => c[i ? "lineTo" : "moveTo"](x * w, y * h));
    c.strokeStyle = linea; c.lineWidth = 2; c.stroke();
    c.lineTo(w, h); c.lineTo(0, h); c.fillStyle = relleno; c.fill();
  }

  function pintar() {
    const w = innerWidth, h = innerHeight, e = devicePixelRatio || 1;
    lienzo.width = w * e; lienzo.height = h * e;
    c.setTransform(e, 0, 0, e, 0, 0);
    c.fillStyle = TINTA; c.fillRect(0, 0, w, h);

    // Todo ocurre a la izquierda del corte.
    const pie = w * 0.38, lx = pie * 0.78 + h * 0.06, ly = h * 0.445, lr = h * 0.215, r = azar(7);
    for (let i = 0; i < 90; i++) {
      const a = (i + r()) / 90 * Math.PI * 2, g = 0.002 + r() * 0.007, d = lr * (1.25 + r() * 0.9), f = w;
      c.fillStyle = `rgba(242,239,230,${0.05 + r() * 0.13})`;
      c.beginPath(); c.moveTo(lx + Math.cos(a) * d, ly + Math.sin(a) * d);
      c.lineTo(lx + Math.cos(a - g) * f, ly + Math.sin(a - g) * f); c.lineTo(lx + Math.cos(a + g) * f, ly + Math.sin(a + g) * f); c.fill();
    }
    trama(0, 0, pie + h * 0.27, h, 7, "#26262e", (x, y) => 0.62 - Math.hypot(x - lx, y - ly) / (h * 1.1));

    c.save();
    c.beginPath(); c.arc(lx, ly, lr, 0, 7); c.fillStyle = PAPEL; c.fill(); c.clip();
    const cajaLuna = [lx - lr, ly - lr, lx + lr, ly + lr];
    trama(...cajaLuna, 6, "#8d8a83", (x, y) => ((x - lx) * 0.8 + (y - ly) * 0.62) / lr * 0.95 - 0.05);
    for (const [dx, dy, t] of [[-0.42, -0.4, 0.17], [0.36, -0.5, 0.1], [0.5, 0.2, 0.2], [-0.2, 0.12, 0.11]])
    {
      const [x, y, r] = [lx + dx * lr, ly + dy * lr, t * lr];
      c.save(); c.beginPath(); c.arc(x, y, r, 0, 7); c.fillStyle = "#c4c1b7"; c.fill(); c.clip();
      trama(x - r, y - r, x + r, y + r, 4.5, "#6f6c66", (px, py) => 0.3 + (px - x + py - y) / r * 0.18);
      c.restore();
    }
    c.restore();

    montes([[0, .6], [.03, .64], [.09, .5], [.13, .62], [.19, .55], [.24, .66], [.29, .49], [.355, .63], [.41, .52], [.47, .65], [.6, .5]], "#2b2b34", "#d8d4ca", w, h);
    montes([[0, .7], [.05, .73], [.12, .64], [.17, .74], [.22, .65], [.3, .75], [.36, .63], [.44, .74], [.6, .65]], "#17171c", "#8a877f", w, h);
  }

  let espera;
  addEventListener("resize", () => { cancelAnimationFrame(espera); espera = requestAnimationFrame(pintar); });
  pintar();
})();
