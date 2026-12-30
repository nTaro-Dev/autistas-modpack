package com.autistas.arreglos.vistamixin;

import com.autistas.arreglos.Vista;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.item.ItemStack;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Redirect;

/** Con un arma de TaCZ, la que se ve es la de TaCZ: el cuerpo no lleva otra copia en la mano. */
@Mixin(targets = "yesman.epicfight.client.renderer.patched.layer.PatchedItemInHandLayer", remap = false)
public abstract class ManosMixin {
    private static final String CAPA = "renderLayer(Lyesman/epicfight/world/capabilities/entitypatch/LivingEntityPatch;Lnet/minecraft/world/entity/LivingEntity;Lnet/minecraft/client/renderer/entity/layers/RenderLayer;Lcom/mojang/blaze3d/vertex/PoseStack;Lnet/minecraft/client/renderer/MultiBufferSource;I[Lyesman/epicfight/api/utils/math/OpenMatrix4f;FFFF)V";

    @Redirect(method = CAPA, at = @At(value = "INVOKE", target = "Lnet/minecraft/world/entity/LivingEntity;m_21205_()Lnet/minecraft/world/item/ItemStack;"), require = 0)
    private ItemStack autistas$manoPrincipal(LivingEntity quien) { return Vista.sinBrazos(quien) ? ItemStack.f_41583_ : quien.m_21205_(); }

    @Redirect(method = CAPA, at = @At(value = "INVOKE", target = "Lnet/minecraft/world/entity/LivingEntity;m_21206_()Lnet/minecraft/world/item/ItemStack;"), require = 0)
    private ItemStack autistas$manoSecundaria(LivingEntity quien) { return Vista.sinBrazos(quien) ? ItemStack.f_41583_ : quien.m_21206_(); }
}
