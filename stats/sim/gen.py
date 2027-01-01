"""Anade a las clases de cliente de mentira de interfaz/sim/gen.py las que usan los stats (nombres SRG). Uso: gen.py CARPETA"""
import runpy, shutil, sys
from pathlib import Path
D = Path(sys.argv[1]); runpy.run_path(str(Path(__file__).parents[2] / "interfaz/sim/gen.py"))
def w(c, s): p = D / (c.replace(".", "/") + ".java"); p.parent.mkdir(parents=True, exist_ok=True); p.write_text(f"package {c.rsplit('.', 1)[0]};\n" + s, encoding="utf-8")
def cambia(c, a, b): p = D / (c.replace(".", "/") + ".java"); t = p.read_text(encoding="utf-8"); assert a in t, (c, a); p.write_text(t.replace(a, b, 1), encoding="utf-8")
w("com.mojang.blaze3d.platform.InputConstants", "public class InputConstants{public static class Key{} public enum Type{KEYSYM}}")
w("net.minecraft.client.KeyMapping", "public class KeyMapping{public KeyMapping(String n,net.minecraftforge.client.settings.IKeyConflictContext c,net.minecraftforge.client.settings.KeyModifier m,com.mojang.blaze3d.platform.InputConstants.Type t,int k,String g){} public boolean m_90859_(){return false;} public boolean m_90832_(int a,int b){return false;}}")
w("net.minecraft.client.player.LocalPlayer", "public abstract class LocalPlayer extends net.minecraft.world.entity.player.Player{public net.minecraft.client.multiplayer.ClientPacketListener f_108617_; LocalPlayer(){super(null,null,0,null);}}")
cambia("net.minecraft.client.Minecraft", "=new net.minecraft.client.player.LocalPlayer();", ";public net.minecraft.client.gui.screens.Screen f_91080_;")
cambia("net.minecraft.client.gui.components.Button", "public void m_87963_(", "public void m_93666_(net.minecraft.network.chat.Component c){m=c;} public void m_87963_(")
cambia("net.minecraft.client.gui.screens.Screen", "public void m_7379_(){}", "public void m_7379_(){} public static boolean m_96638_(){return false;}")
shutil.rmtree(D / "com/sinergia"); (D / "net/minecraftforge/fml/ModList.java").unlink(); (D / "net/minecraft/sounds/SoundEvents.java").unlink()   # estas, las de verdad
