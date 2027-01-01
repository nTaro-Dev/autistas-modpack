package com.autistas.arreglos;

import java.util.List;
import java.util.Map;
import java.util.Set;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.MethodNode;
import org.spongepowered.asm.mixin.extensibility.IMixinConfigPlugin;
import org.spongepowered.asm.mixin.extensibility.IMixinInfo;

/**
 * Forge crea los mods en paralelo, y UnionLib y Reforged escriben a la vez en las listas de UnionLib, que no estan preparadas para eso.
 * Algunas veces, al azar, la lista se corrompia y el juego o el servidor no abrian. Aqui esos metodos pasan a ir de uno en uno.
 */
public final class UnionPlugin implements IMixinConfigPlugin {
    private static final Map<String, Set<String>> UNO_A_UNO = Map.of("RegistroMixin", Set.of("registerMod"), "AjustesMixin", Set.of("handleConfigEvent", "registerConfig"));

    @Override public void postApply(String objetivo, ClassNode clase, String mixin, IMixinInfo info) {
        Set<String> cuales = UNO_A_UNO.getOrDefault(mixin.substring(mixin.lastIndexOf('.') + 1), Set.of());
        for (MethodNode m : clase.methods) if (cuales.contains(m.name) && (m.access & Opcodes.ACC_STATIC) != 0) m.access |= Opcodes.ACC_SYNCHRONIZED;
    }
    @Override public void onLoad(String paquete) { }
    @Override public String getRefMapperConfig() { return null; }
    @Override public boolean shouldApplyMixin(String objetivo, String mixin) { return true; }
    @Override public void acceptTargets(Set<String> mios, Set<String> otros) { }
    @Override public List<String> getMixins() { return null; }
    @Override public void preApply(String objetivo, ClassNode clase, String mixin, IMixinInfo info) { }
}
