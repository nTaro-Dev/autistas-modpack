package com.sinergia.client;

import java.util.Comparator;
import java.util.List;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.PlayerFaceRenderer;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.multiplayer.PlayerInfo;
import net.minecraft.network.chat.Component;

/** Lista de jugadores con TPA, traer, regalar y trueque. Cada boton solo envia el comando del servidor. */
public class PantallaSocial extends Screen {
    private static final int FILA = 26, ANCHO = 330;
    private static final String[] COMANDO = {"tpa", "tpaaqui", "regalar", "trueque"};
    private List<PlayerInfo> jugadores = List.of();
    private int pagina, porPagina, x0, y0;

    public PantallaSocial() { super(Component.translatable("menu.sinergia.social")); }

    @Override
    protected void init() {
        jugadores = minecraft.player.connection.getOnlinePlayers().stream().filter(p -> !p.getProfile().getId().equals(minecraft.player.getUUID()))
                .sorted(Comparator.comparing(p -> p.getProfile().getName(), String.CASE_INSENSITIVE_ORDER)).toList();
        porPagina = Math.max(1, Math.min(7, (height - 110) / FILA));
        int paginas = Math.max(1, (jugadores.size() + porPagina - 1) / porPagina);
        pagina = Math.min(pagina, paginas - 1);
        x0 = (width - ANCHO) / 2;
        y0 = Math.max(44, (height - porPagina * FILA) / 2);
        for (int i = 0; i < porPagina && pagina * porPagina + i < jugadores.size(); i++) {
            String nombre = jugadores.get(pagina * porPagina + i).getProfile().getName();
            for (int b = 0; b < 4; b++) {
                String c = COMANDO[b] + " " + nombre;
                addRenderableWidget(new BotonManga(x0 + 118 + b * 53, y0 + i * FILA + 3, 48, 18, Component.translatable("menu.sinergia." + COMANDO[b]), z -> enviar(c)));
            }
        }
        int y = y0 + porPagina * FILA + 8;
        addRenderableWidget(new BotonManga(x0 + 4, y, 100, 18, Component.translatable("menu.sinergia.aceptar"), z -> enviar("tpaceptar")));
        addRenderableWidget(new BotonManga(x0 + 110, y, 100, 18, Component.translatable("menu.sinergia.rechazar"), z -> enviar("tpdenegar")));
        if (paginas > 1) {
            addRenderableWidget(new BotonManga(x0 + 250, y, 34, 18, Component.literal("<"), z -> pasar(-1, paginas)));
            addRenderableWidget(new BotonManga(x0 + 290, y, 34, 18, Component.literal(">"), z -> pasar(1, paginas)));
        }
    }

    private void pasar(int d, int paginas) { pagina = Math.floorMod(pagina + d, paginas); rebuildWidgets(); }

    private void enviar(String comando) { onClose(); minecraft.player.connection.sendCommand(comando); }

    @Override
    public void render(GuiGraphics g, int mx, int my, float dt) {
        renderBackground(g);
        int alto = porPagina * FILA + 40;
        g.fill(x0 - 8, y0 - 10, x0 + ANCHO + 8, y0 - 10 + alto, BotonManga.PAPEL);
        g.fill(x0 - 6, y0 - 8, x0 + ANCHO + 6, y0 - 12 + alto, BotonManga.TINTA);
        int tw = font.width(title) + 28;
        BotonManga.inclinado(g, (width - tw) / 2, y0 - 30, tw, 18, BotonManga.PAPEL);
        g.drawString(font, title, (width - font.width(title)) / 2, y0 - 25, BotonManga.TINTA, false);
        for (int i = 0; i < porPagina && pagina * porPagina + i < jugadores.size(); i++) {
            PlayerInfo p = jugadores.get(pagina * porPagina + i);
            int y = y0 + i * FILA;
            if (i % 2 == 0) g.fill(x0, y, x0 + ANCHO, y + FILA - 2, 0xFF17171C);
            g.fill(x0 + 5, y + 3, x0 + 23, y + 21, BotonManga.PAPEL);
            PlayerFaceRenderer.draw(g, p.getSkinLocation(), x0 + 6, y + 4, 16);
            g.drawString(font, font.plainSubstrByWidth(p.getProfile().getName(), 84), x0 + 29, y + 8, 0xFFFFFF);
        }
        if (jugadores.isEmpty()) g.drawCenteredString(font, Component.translatable("menu.sinergia.nadie"), width / 2, y0 + 20, 0xFFB8B8C0);
        super.render(g, mx, my, dt);
    }

    @Override public boolean isPauseScreen() { return false; }
}
