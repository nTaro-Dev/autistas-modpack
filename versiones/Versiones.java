package com.autistas.versiones;

import cpw.mods.modlauncher.api.IEnvironment;
import cpw.mods.modlauncher.api.ITransformationService;
import cpw.mods.modlauncher.api.ITransformer;
import java.util.List;
import java.util.Set;
import net.minecraftforge.fml.loading.VersionSupportMatrix;

/** El puente ParCool x Epic Fight pide Epic Fight 20.15.5, pero todo lo que usa ya esta en la 20.15.4, el tope del puente de armaduras
 *  de Iron's Spells. Se anota la 20.15.5 como equivalente en la tabla que Forge consulta al revisar versiones; ningun mod se modifica. */
public class Versiones implements ITransformationService {
    @Override public String name() { return "autistas_versiones"; }
    @Override public void onLoad(IEnvironment env, Set<String> otros) {}
    @Override public void initialize(IEnvironment env) {
        try {
            var add = VersionSupportMatrix.class.getDeclaredMethod("add", String.class, String.class);
            add.setAccessible(true);
            add.invoke(null, "mod.epicfight", "20.15.5");
        } catch (ReflectiveOperationException | RuntimeException e) {
            System.err.println("[autistas_versiones] Forge mostrara el aviso de version de Epic Fight: " + e);
        }
    }
    @SuppressWarnings("rawtypes")
    @Override public List<ITransformer> transformers() { return List.of(); }
}
