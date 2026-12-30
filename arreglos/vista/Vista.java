package com.autistas.arreglos;

import dev.tr7zw.firstperson.FirstPersonModelCore;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.eventbus.api.EventPriority;
import yesman.epicfight.api.client.forgeevent.PrepareModelEvent;
import yesman.epicfight.api.client.model.SkinnedMesh.SkinnedMeshPart;
import yesman.epicfight.client.mesh.HumanoidMesh;

/** Solo cliente: ayuda a que First-person Model, Epic Fight y Figura dibujen juntos tu cuerpo en primera persona. */
public final class Vista {
    private Vista() { }

    static void registrar() { MinecraftForge.EVENT_BUS.addListener(EventPriority.LOWEST, Vista::preparar); }

    /** First-person Model esta dibujando ahora mismo tu propio cuerpo, con la camara dentro. */
    public static boolean cuerpo(Object quien) {
        FirstPersonModelCore f = FirstPersonModelCore.instance;
        return f != null && f.isRenderingPlayer() && quien instanceof Player p && p.m_7578_();
    }

    /** Ademas las manos las pinta otro (un arma de TaCZ, un mapa...): el cuerpo va sin brazos ni objetos para que no salgan dos veces. */
    public static boolean sinBrazos(Object quien) {
        return cuerpo(quien) && FirstPersonModelCore.instance.getLogicHandler().hideArmsAndItems((LivingEntity) quien);
    }

    /** El cuerpo en primera persona esta encendido (tecla 6 del teclado numerico) y ningun mod lo impide. */
    public static boolean activa() {
        FirstPersonModelCore f = FirstPersonModelCore.instance;
        return f != null && f.getLogicHandler().shouldApplyThirdPerson(false);
    }

    /** Va el ultimo: Fightura vuelve a mostrar la cabeza si el avatar deja visible la de Minecraft. */
    private static void preparar(PrepareModelEvent e) {
        Object quien = e.getEntityPatch().getOriginal();
        if (!cuerpo(quien) || !(e.getMesh() instanceof HumanoidMesh m)) return;
        oculta(m.head, m.hat);
        if (sinBrazos(quien)) oculta(m.leftArm, m.rightArm, m.leftSleeve, m.rightSleeve);
    }

    private static void oculta(SkinnedMeshPart... partes) { for (SkinnedMeshPart p : partes) if (p != null) p.setHidden(true); }
}
