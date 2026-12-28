package com.sinergia.client;

import com.mojang.blaze3d.systems.RenderSystem;
import com.mojang.blaze3d.vertex.VertexConsumer;
import com.mojang.math.Axis;
import java.util.Arrays;
import java.util.Random;
import net.minecraft.Util;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.renderer.RenderType;
import net.minecraft.client.resources.sounds.SimpleSoundInstance;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.sounds.SoundEvents;
import org.joml.Matrix4f;

/** Intro de 6 s: tres viñetas entran una a una, un corte las rompe y cae el logo. Cualquier tecla o clic la salta. */
public class Intro extends Screen {
    private static final float ENTRA = 0.5f, PASO = 0.85f, CORTE = 3.3f, FIN = 6f;
    private static final ResourceLocation[] VINETA = {Cliente.textura("intro_1"), Cliente.textura("intro_2"), Cliente.textura("intro_3")};
    private static final String[] TITULO = {"intro.sinergia.1", "intro.sinergia.2", "intro.sinergia.3"};
    private final Personaje.Escena[] escenas = Arrays.stream(Personaje.Tema.values()).map(Personaje.Tema::alAzar).toArray(Personaje.Escena[]::new);
    private final MenuPrincipal menu = new MenuPrincipal();   // el logo aparece sobre el mismo heroe que tendra el menu
    private long inicio = -1;
    private int golpes;

    public Intro() { super(Component.literal("Autistas")); }

    private void suena(SoundEvent s, float tono) { minecraft.getSoundManager().play(SimpleSoundInstance.forUI(s, tono, 0.6f)); }

    @Override
    public void render(GuiGraphics g, int mx, int my, float dt) {
        if (inicio < 0) {   // empieza cuando desaparece la pantalla de carga
            if (minecraft.getOverlay() != null) { g.fill(0, 0, width, height, BotonManga.TINTA); return; }
            inicio = Util.getMillis();
        }
        float t = (Util.getMillis() - inicio) / 1000f;
        if (t >= FIN) { onClose(); return; }
        g.fill(0, 0, width, height, BotonManga.TINTA);
        RenderSystem.enableBlend();
        if (t < CORTE) vinetas(g, t); else logo(g, t - CORTE);
        Component saltar = Component.translatable("intro.sinergia.saltar");
        g.drawString(font, saltar, width - font.width(saltar) - 8, height - 14, 0xFF77777F, false);
    }

    private void vinetas(GuiGraphics g, float t) {
        int margen = 10, w = (width - margen * 4) / 3, h = height - 46;
        for (int i = 0; i < 3; i++) {
            float p = (t - ENTRA - i * PASO) / 0.28f;
            if (p <= 0) continue;
            if (golpes == i) { golpes++; suena(SoundEvents.PLAYER_ATTACK_SWEEP, 0.7f + i * 0.2f); }
            float e = 1 - (float) Math.pow(1 - Math.min(1, p), 3);
            int x = margen + i * (w + margen), y = 20 + Math.round((1 - e) * (i % 2 == 0 ? -height : height));
            g.fill(x - 2, y - 2, x + w + 2, y + h + 2, BotonManga.PAPEL);
            // recorta el centro de la viñeta (512x1024) a la proporcion del hueco
            float prop = Math.min(512f / w, 1024f / h);
            int uw = Math.round(w * prop), uh = Math.round(h * prop);
            g.blit(VINETA[i], x, y, w, h, (512 - uw) / 2f, (1024 - uh) / 2f, uw, uh, 512, 1024);
            g.enableScissor(x, y, x + w, y + h);
            Personaje.dibujar(g, x + w * escenas[i].pose().centro(), y + h * 1.22f, h * 0.98f, escenas[i]);
            g.disableScissor();
            Component c = Component.translatable(TITULO[i]);
            int cw = font.width(c) + 12;
            g.fill(x + 6, y + h - 24, x + 6 + cw, y + h - 6, BotonManga.TINTA);
            g.fill(x + 7, y + h - 23, x + 5 + cw, y + h - 7, BotonManga.PAPEL);
            g.drawString(font, c, x + 12, y + h - 19, BotonManga.TINTA, false);
        }
        float corte = (t - CORTE + 0.18f) / 0.18f;   // tajo diagonal rojo justo antes del impacto
        if (corte > 0) {
            g.pose().pushPose();
            g.pose().translate(width / 2f, height / 2f, 0);
            g.pose().mulPose(Axis.ZP.rotationDegrees(-24));
            int largo = Math.round(corte * width * 1.4f);
            g.fill(-width, -4, -width + largo * 2, 4, BotonManga.PAPEL);
            g.fill(-width, -2, -width + largo * 2, 2, BotonManga.ROJO);
            g.pose().popPose();
        }
    }

    /** Lineas de velocidad hacia el centro; cambian doce veces por segundo, como animacion a pocos cuadros. */
    private void lineas(GuiGraphics g, int cuadro) {
        Random azar = new Random(cuadro);
        float cx = width / 2f, cy = height / 2f, lejos = width + height;
        VertexConsumer v = g.bufferSource().getBuffer(RenderType.gui());
        Matrix4f m = g.pose().last().pose();
        for (int i = 0; i < 64; i++) {
            double a = (i + azar.nextFloat()) * Math.PI / 32, grosor = 0.004 + azar.nextFloat() * 0.018;
            float cerca = Math.min(width, height) * (0.42f + azar.nextFloat() * 0.3f);
            float px = cx + (float) Math.cos(a) * cerca, py = cy + (float) Math.sin(a) * cerca;
            for (double[] q : new double[][] {{px, py}, {cx + Math.cos(a + grosor) * lejos, cy + Math.sin(a + grosor) * lejos}, {cx + Math.cos(a - grosor) * lejos, cy + Math.sin(a - grosor) * lejos}, {px, py}})
                v.vertex(m, (float) q[0], (float) q[1], 0).color(242, 239, 230, 235).endVertex();
        }
        g.flush();
    }

    private void logo(GuiGraphics g, float t) {
        if (golpes == 3) { golpes++; suena(SoundEvents.ANVIL_LAND, 0.6f); suena(SoundEvents.PLAYER_ATTACK_CRIT, 0.8f); }
        float temblor = Math.max(0, 0.35f - t) * 24;
        float sx = (float) Math.sin(t * 90) * temblor, sy = (float) Math.cos(t * 70) * temblor;
        menu.fondo(g, width, height, sx, sy);
        g.fill(0, 0, width, height, 0x90000000);
        lineas(g, (int) (t * 12));
        float escala = 1 + 2.2f * (float) Math.pow(Math.max(0, 1 - t / 0.18f), 2);
        int lw = Math.min(width * 3 / 4, 420), lh = lw / 4;
        g.pose().pushPose();
        g.pose().translate(width / 2f + sx, height / 2f + sy, 0);
        g.pose().scale(escala, escala, 1);
        g.blit(MenuPrincipal.LOGO, -lw / 2, -lh / 2, lw, lh, 0, 0, 1024, 256, 1024, 256);
        g.pose().popPose();
        if (t > 0.7f) {
            Component c = Component.translatable("intro.sinergia.lema");
            int w = font.width(c);
            g.fill((width - w) / 2 - 8, height / 2 + lh / 2 + 8, (width + w) / 2 + 8, height / 2 + lh / 2 + 26, BotonManga.PAPEL);
            g.drawString(font, c, (width - w) / 2, height / 2 + lh / 2 + 13, BotonManga.TINTA, false);
        }
        float destello = 1 - t / 0.25f;
        if (destello > 0) g.fill(0, 0, width, height, (int) (destello * 255) << 24 | 0xFFFFFF);
        float cierre = (t - (FIN - CORTE - 0.4f)) / 0.4f;
        if (cierre > 0) g.fill(0, 0, width, height, (int) (Math.min(1, cierre) * 255) << 24);
    }

    @Override public boolean keyPressed(int tecla, int scan, int mod) { onClose(); return true; }
    @Override public boolean mouseClicked(double x, double y, int boton) { onClose(); return true; }
    @Override public void onClose() { minecraft.setScreen(menu); }
}
