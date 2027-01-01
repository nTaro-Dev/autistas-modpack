package com.sinergia.client;
import java.awt.image.BufferedImage; import java.util.*; import net.minecraft.client.gui.GuiGraphics; import net.minecraft.client.gui.screens.Screen;
public class Foto {
    static void foto(Screen s, int w, int h, int esc, int mx, int my, String f, long... espera) throws Exception {
        s.abre(w, h); int i = 0;
        for (long e : espera) { Thread.sleep(e); BufferedImage im = new BufferedImage(w * esc, h * esc, 1); var g = new GuiGraphics(im.createGraphics(), esc); for (int k = 0; k < 12; k++) s.m_88315_(g, mx, my, 1); javax.imageio.ImageIO.write(im, "png", new java.io.File(f + (i++) + ".png")); }
    }
    public static void main(String[] a) throws Exception {
        net.minecraft.SharedConstants.m_142977_();
        net.minecraft.locale.Language.m_128114_(new net.minecraft.locale.Language() {
            final Map<String, String> m = new HashMap<>(); { var j = com.google.gson.JsonParser.parseString(java.nio.file.Files.readString(java.nio.file.Path.of(a[0]))).getAsJsonObject(); j.entrySet().forEach(e -> m.put(e.getKey(), e.getValue().getAsString())); m.putAll(Map.of("menu.multiplayer", "Multijugador", "menu.singleplayer", "Un jugador", "fml.menu.mods", "Mods", "menu.options", "Opciones...", "menu.quit", "Salir del juego", "options.language", "Idioma...")); }
            public String m_118919_(String k, String d) { return m.getOrDefault(k, d); } public boolean m_6722_(String k) { return m.containsKey(k); } public boolean m_6627_() { return false; } public net.minecraft.util.FormattedCharSequence m_5536_(net.minecraft.network.chat.FormattedText t) { return null; }
        });
        foto(new MenuPrincipal(), 640, 360, 3, 60, 130, a[1] + "/menu", 700); foto(new MenuPrincipal(), 427, 240, 3, 300, 60, a[1] + "/chico", 700); foto(new MenuPrincipal(), 480, 270, 4, 60, 200, a[1] + "/medio", 700);
        foto(new Intro(), 640, 360, 2, 0, 0, a[1] + "/intro", 0, 700, 600, 950, 700, 1300);
        for (String n : "Steve Alex Lunaria Creeperin Forjador".split(" ")) net.minecraft.client.Minecraft.m_91087_().f_91074_.f_108617_.l.add(new net.minecraft.client.multiplayer.PlayerInfo(n));
        foto(new PantallaSocial(), 480, 270, 3, 240, 90, a[1] + "/social", 10);
    }
}
