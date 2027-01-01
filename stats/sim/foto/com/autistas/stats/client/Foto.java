package com.autistas.stats.client;
import java.awt.image.BufferedImage; import java.util.*; import net.minecraft.client.gui.GuiGraphics;
public class Foto {
    static void foto(int w, int h, int esc, int mx, int my, String f) throws Exception {
        PantallaStats s = new PantallaStats(); s.abre(w, h); BufferedImage im = new BufferedImage(w * esc, h * esc, 1); var g = new GuiGraphics(im.createGraphics(), esc);
        g.m_280509_(0, 0, w, h, 0xFF5C7A52); for (int k = 0; k < 12; k++) s.m_88315_(g, mx, my, 1); javax.imageio.ImageIO.write(im, "png", new java.io.File(f));
    }
    public static void main(String[] a) throws Exception {
        net.minecraft.locale.Language.m_128114_(new net.minecraft.locale.Language() {
            final Map<String, String> m = new HashMap<>(); { var j = com.google.gson.JsonParser.parseString(java.nio.file.Files.readString(java.nio.file.Path.of(a[0]))).getAsJsonObject(); j.entrySet().forEach(e -> m.put(e.getKey(), e.getValue().getAsString())); }
            public String m_118919_(String k, String d) { return m.getOrDefault(k, d); } public boolean m_6722_(String k) { return m.containsKey(k); } public boolean m_6627_() { return false; } public net.minecraft.util.FormattedCharSequence m_5536_(net.minecraft.network.chat.FormattedText t) { return null; }
        });
        foto(640, 360, 2, 470, 115, a[1] + "/stats.png"); foto(427, 240, 3, 330, 60, a[1] + "/stats-chico.png");
    }
}
