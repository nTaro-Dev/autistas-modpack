package com.autistas.guardia.mixin;

import com.minhhjjj.epicfighttinkercompat.skill.SkillToItemDictionary;
import java.util.Map;
import java.util.function.BiFunction;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;
import slimeknights.tconstruct.library.modifiers.ModifierEntry;
import slimeknights.tconstruct.library.modifiers.ModifierHooks;
import slimeknights.tconstruct.library.modifiers.ModifierId;
import slimeknights.tconstruct.library.tools.item.ModifiableItem;
import slimeknights.tconstruct.library.tools.nbt.ToolStack;
import yesman.epicfight.skill.guard.GuardSkill;
import yesman.epicfight.world.capabilities.entitypatch.player.PlayerPatch;
import yesman.epicfight.world.capabilities.item.CapabilityItem;

/**
 * epicfighttinkercompat solo permite la guardia si la herramienta lleva la mejora "Blocking".
 * Aqui se responde antes que el (prioridad 500 frente a 1000) con la regla normal de Epic Fight.
 * No se toca nada si la herramienta ya lleva Blocking o si su clic derecho hace otra cosa
 * (lanzar, escupir fluido...): esas siguen como las dejo el puente.
 * Los nombres m_xxxxx_ son los SRG con los que corre Forge 1.20.1.
 */
@Mixin(value = GuardSkill.class, remap = false, priority = 500)
public abstract class GuardSkillMixin {
    private static final ModifierId autistas$BLOCKING = new ModifierId("tconstruct", "blocking");

    @Shadow
    @SuppressWarnings("rawtypes")
    protected abstract Map getGuardMotionMap(GuardSkill.BlockType tipo);

    @Inject(method = "isHoldingWeaponAvailable", at = @At("HEAD"), cancellable = true)
    @SuppressWarnings({"unchecked", "rawtypes"})
    private void autistas$guardiaSinMejora(PlayerPatch<?> patch, CapabilityItem arma, GuardSkill.BlockType tipo,
                                           CallbackInfoReturnable<Boolean> cir) {
        if (patch == null || arma == null) return;
        Player jugador = patch.getOriginal();
        if (jugador == null) return;
        ItemStack stack = SkillToItemDictionary.getRealItemStack();
        if (stack == null || stack.m_41619_()) stack = jugador.m_21205_();
        if (stack.m_41619_() || !(stack.m_41720_() instanceof ModifiableItem)) return;

        ToolStack herramienta = ToolStack.from(stack);
        if (herramienta.isBroken() || herramienta.getModifierLevel(autistas$BLOCKING) > 0) return;
        for (ModifierEntry mejora : herramienta.getModifierList()) {
            if (mejora.getModifier().getHooks().hasHook(ModifierHooks.GENERAL_INTERACT)) return;
        }

        if (arma.getGuardMotion((GuardSkill) (Object) this, tipo, patch) != null) {
            cir.setReturnValue(true);
            return;
        }
        BiFunction animacion = (BiFunction) getGuardMotionMap(tipo).get(arma.getWeaponCategory());
        cir.setReturnValue(animacion != null && animacion.apply(arma, patch) != null);
    }
}
