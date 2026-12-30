package com.autistas.arreglos;

import java.util.List;
import java.util.Map;
import java.util.Set;
import net.minecraftforge.fml.loading.LoadingModList;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.FrameNode;
import org.objectweb.asm.tree.InsnList;
import org.objectweb.asm.tree.InsnNode;
import org.objectweb.asm.tree.JumpInsnNode;
import org.objectweb.asm.tree.LabelNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;
import org.spongepowered.asm.mixin.extensibility.IMixinConfigPlugin;
import org.spongepowered.asm.mixin.extensibility.IMixinInfo;

/** Los parches de primera persona solo se aplican si estan los mods que unen: asi se puede quitar cualquiera sin que el juego se cierre. */
public final class VistaPlugin implements IMixinConfigPlugin {
    private static final Map<String, List<String>> PIDE = Map.of(
        "AvatarMixin", List.of("firstperson", "figura"), "FighturaMixin", List.of("firstperson", "fightura"),
        "CascoMixin", List.of("firstperson"), "ManosMixin", List.of("firstperson"), "BrazosMixin", List.of("firstperson", "ef_fpm_fix"));

    @Override public boolean shouldApplyMixin(String objetivo, String mixin) {
        var mods = LoadingModList.get();
        return mods != null && PIDE.getOrDefault(mixin.substring(mixin.lastIndexOf('.') + 1), List.of()).stream().allMatch(m -> mods.getModFileById(m) != null);
    }
    @Override public void onLoad(String paquete) { }
    @Override public String getRefMapperConfig() { return null; }
    @Override public void acceptTargets(Set<String> mios, Set<String> otros) { }
    @Override public List<String> getMixins() { return null; }
    @Override public void preApply(String objetivo, ClassNode clase, String mixin, IMixinInfo info) { }

    /**
     * El puente (ef_fpm_fix) anula siempre los brazos de Epic Fight. Si apagas el cuerpo con su tecla, te quedabas sin nada en pantalla.
     * Su parche entra en la clase con un nombre que cambia en cada arranque (handler$xxx$onRender): aqui se le antepone "si no se ve el cuerpo, no hagas nada".
     */
    @Override public void postApply(String objetivo, ClassNode clase, String mixin, IMixinInfo info) {
        if (!mixin.endsWith(".BrazosMixin")) return;
        for (MethodNode m : clase.methods) {
            if (!m.name.startsWith("handler$") || !m.name.endsWith("$onRender") || !m.desc.endsWith("CallbackInfo;)V")) continue;
            LabelNode sigue = new LabelNode();
            InsnList antes = new InsnList();
            antes.add(new MethodInsnNode(Opcodes.INVOKESTATIC, "com/autistas/arreglos/Vista", "activa", "()Z", false));
            antes.add(new JumpInsnNode(Opcodes.IFNE, sigue));
            antes.add(new InsnNode(Opcodes.RETURN));
            antes.add(sigue);
            antes.add(new FrameNode(Opcodes.F_SAME, 0, null, 0, null));
            m.instructions.insert(antes);
        }
    }
}
