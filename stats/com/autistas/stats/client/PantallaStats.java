package com.autistas.stats.client;

import com.autistas.stats.Ajustes;
import com.autistas.stats.Red;
import com.autistas.stats.Stat;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

/** Mayus+K: los seis stats, su nivel y lo que cuesta el siguiente. Nombres SRG. */
public class PantallaStats extends Screen {
    private static final int FILA = 30, ANCHO = 340, BOTON = 76;
    private final Boton[] botones = new Boton[Stat.TODOS.length];
    private int x0, y0;

    public PantallaStats() { super(Component.m_237115_("stats.autistas.titulo")); }

    @Override
    protected void m_7856_() {
        x0 = (f_96543_ - ANCHO) / 2;
        y0 = Math.max(26, (f_96544_ - Stat.TODOS.length * FILA - 16) / 2);
        for (Stat s : Stat.TODOS) {
            int i = s.ordinal();
            // Mayus sube de diez en diez.
            botones[i] = m_142416_(new Boton(x0 + ANCHO - BOTON - 5, y0 + i * FILA + 6, BOTON, 17, Component.m_237113_(""), z -> Red.pedirSubir(s, Screen.m_96638_() ? 10 : 1)));
        }
    }

    @Override
    public void m_88315_(GuiGraphics g, int mx, int my, float dt) {
        m_280273_(g);
        int alto = Stat.TODOS.length * FILA + 36, tw = f_96547_.m_92852_(f_96539_) + 32, xp = Cliente.xp(), max = Ajustes.nivelMax();
        Boton.placa(g, x0 - 10, y0 - 12, ANCHO + 20, alto, Boton.LATON_OSCURO, 0xF00D1420);
        Boton.placa(g, x0 - 8, y0 - 10, ANCHO + 16, alto - 4, Boton.FILO, 0xFF111C2A);
        Boton.placa(g, (f_96543_ - tw) / 2, y0 - 22, tw, 18, Boton.LATON, 0xFF1B2C3A);
        g.m_280614_(f_96547_, f_96539_, (f_96543_ - f_96547_.m_92852_(f_96539_)) / 2, y0 - 17, Boton.LATON, true);
        for (Stat s : Stat.TODOS) {
            int n = Cliente.nivel(s), y = y0 + s.ordinal() * FILA, ancho = ANCHO - BOTON - 24, coste = Ajustes.coste(n);
            if (s.ordinal() % 2 == 0) g.m_280509_(x0, y, x0 + ANCHO, y + FILA - 2, 0xFF172637);
            g.m_280509_(x0, y, x0 + 2, y + FILA - 2, s.color);
            g.m_280614_(f_96547_, Component.m_237115_("stats.autistas." + s.id), x0 + 9, y + 3, Boton.HUESO, true);
            derecha(g, Component.m_237110_("stats.autistas.nivel", n, max), x0 + 9 + ancho, y + 3, Boton.GRIS);
            g.m_280509_(x0 + 9, y + 13, x0 + 9 + ancho, y + 16, 0xFF0A111A);
            g.m_280509_(x0 + 9, y + 13, x0 + 9 + ancho * n / max, y + 16, s.color);
            g.m_280614_(f_96547_, Component.m_237115_("stats.autistas." + s.id + ".desc"), x0 + 9, y + 18, Boton.GRIS, false);
            derecha(g, Component.m_237110_("stats.autistas.bono", Math.round(Ajustes.bono(n) * 100)), x0 + 9 + ancho, y + 18, s.color);
            Boton b = botones[s.ordinal()];
            b.f_93623_ = n < max && xp >= coste;
            b.m_93666_(n >= max ? Component.m_237115_("stats.autistas.maximo") : Component.m_237110_("stats.autistas.subir", coste));
        }
        int y = y0 + Stat.TODOS.length * FILA + 4;
        g.m_280614_(f_96547_, Component.m_237110_("stats.autistas.xp", xp), x0 + 9, y, Boton.AURORA, true);
        derecha(g, Component.m_237115_("stats.autistas.ayuda"), x0 + ANCHO - 5, y, Boton.GRIS);
        super.m_88315_(g, mx, my, dt);
    }

    private void derecha(GuiGraphics g, Component t, int x, int y, int color) { g.m_280614_(f_96547_, t, x - f_96547_.m_92852_(t), y, color, true); }

    @Override
    public boolean m_7933_(int tecla, int codigo, int mod) {
        if (Cliente.TECLA.m_90832_(tecla, codigo)) { m_7379_(); return true; }   // la misma tecla la cierra
        return super.m_7933_(tecla, codigo, mod);
    }

    @Override public boolean m_7043_() { return false; }
}
