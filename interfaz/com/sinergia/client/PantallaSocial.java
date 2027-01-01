package com.sinergia.client;

import java.util.Comparator;
import java.util.List;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.PlayerFaceRenderer;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.multiplayer.PlayerInfo;
import net.minecraft.network.chat.Component;

/** Lista de jugadores con TPA, traer, regalar y trueque. Cada boton solo envia el comando del servidor. Nombres SRG. */
public class PantallaSocial extends Screen {
    private static final int FILA = 26, ANCHO = 330;
    private static final String[] COMANDO = {"tpa", "tpaaqui", "regalar", "trueque"};
    private List<PlayerInfo> jugadores = List.of();
    private int pagina, porPagina, x0, y0;

    public PantallaSocial() { super(Component.m_237115_("menu.sinergia.social")); }

    @Override
    protected void m_7856_() {
        jugadores = f_96541_.f_91074_.f_108617_.m_105142_().stream().filter(p -> !p.m_105312_().getId().equals(f_96541_.f_91074_.m_20148_()))
                .sorted(Comparator.comparing((PlayerInfo p) -> p.m_105312_().getName(), String.CASE_INSENSITIVE_ORDER)).toList();
        porPagina = Math.max(1, Math.min(7, (f_96544_ - 110) / FILA));
        int paginas = Math.max(1, (jugadores.size() + porPagina - 1) / porPagina);
        pagina = Math.min(pagina, paginas - 1);
        x0 = (f_96543_ - ANCHO) / 2;
        y0 = Math.max(44, (f_96544_ - porPagina * FILA) / 2);
        for (int i = 0; i < porPagina && pagina * porPagina + i < jugadores.size(); i++) {
            String nombre = jugadores.get(pagina * porPagina + i).m_105312_().getName();
            for (int b = 0; b < 4; b++) {
                String c = COMANDO[b] + " " + nombre;
                m_142416_(new BotonManga(x0 + 118 + b * 53, y0 + i * FILA + 3, 48, 18, Component.m_237115_("menu.sinergia." + COMANDO[b]), z -> enviar(c)));
            }
        }
        int y = y0 + porPagina * FILA + 8;
        m_142416_(new BotonManga(x0 + 4, y, 110, 18, Component.m_237115_("menu.sinergia.aceptar"), z -> enviar("tpaceptar")));
        m_142416_(new BotonManga(x0 + 120, y, 110, 18, Component.m_237115_("menu.sinergia.rechazar"), z -> enviar("tpdenegar")));
        if (paginas > 1) {
            m_142416_(new BotonManga(x0 + 250, y, 34, 18, Component.m_237113_("<"), z -> pasar(-1, paginas)));
            m_142416_(new BotonManga(x0 + 290, y, 34, 18, Component.m_237113_(">"), z -> pasar(1, paginas)));
        }
    }

    private void pasar(int d, int paginas) { pagina = Math.floorMod(pagina + d, paginas); m_232761_(); }

    private void enviar(String comando) { m_7379_(); f_96541_.f_91074_.f_108617_.m_246623_(comando); }

    @Override
    public void m_88315_(GuiGraphics g, int mx, int my, float dt) {
        m_280273_(g);
        int alto = porPagina * FILA + 46, tw = f_96547_.m_92852_(f_96539_) + 32;
        BotonManga.placa(g, x0 - 10, y0 - 12, ANCHO + 20, alto, BotonManga.LATON_OSCURO, 0xF00D1420);
        BotonManga.placa(g, x0 - 8, y0 - 10, ANCHO + 16, alto - 4, BotonManga.FILO, 0xFF111C2A);
        BotonManga.placa(g, (f_96543_ - tw) / 2, y0 - 22, tw, 18, BotonManga.LATON, 0xFF1B2C3A);
        g.m_280614_(f_96547_, f_96539_, (f_96543_ - f_96547_.m_92852_(f_96539_)) / 2, y0 - 17, BotonManga.LATON, true);
        for (int i = 0; i < porPagina && pagina * porPagina + i < jugadores.size(); i++) {
            PlayerInfo p = jugadores.get(pagina * porPagina + i);
            int y = y0 + i * FILA;
            if (i % 2 == 0) g.m_280509_(x0, y, x0 + ANCHO, y + FILA - 2, 0xFF172637);
            g.m_280509_(x0 + 5, y + 3, x0 + 23, y + 21, BotonManga.LATON_OSCURO);
            PlayerFaceRenderer.m_280354_(g, p.m_105337_(), x0 + 6, y + 4, 16);
            g.m_280488_(f_96547_, f_96547_.m_92834_(p.m_105312_().getName(), 84), x0 + 29, y + 8, 0xFFF0E6CF);
        }
        if (jugadores.isEmpty()) g.m_280653_(f_96547_, Component.m_237115_("menu.sinergia.nadie"), f_96543_ / 2, y0 + 20, 0xFFA9B6B8);
        super.m_88315_(g, mx, my, dt);
    }

    @Override public boolean m_7043_() { return false; }
}
