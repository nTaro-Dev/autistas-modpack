package com.autistas.stats.mixin;

import com.autistas.stats.Categoria;
import com.p1nero.dpr.skill.RewardSkill;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.ModifyArg;
import yesman.epicfight.skill.SkillCategory;

/** Las 32 pasivas de Dodge Parry Reward se crean aqui como pasivas normales: pasan a la categoria propia. */
@Mixin(value = RewardSkill.class, remap = false)
abstract class RecompensaMixin {
    @ModifyArg(method = "createParryRewardSkill", at = @At(value = "INVOKE", target = "Lcom/p1nero/dpr/skill/RewardSkill$Builder;setCategory(Lyesman/epicfight/skill/SkillCategory;)Lyesman/epicfight/skill/SkillBuilder;"))
    private static SkillCategory autistas$categoria(SkillCategory c) { return Categoria.DODGE_PARRY_REWARD; }
}
