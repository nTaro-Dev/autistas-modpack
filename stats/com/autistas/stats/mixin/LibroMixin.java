package com.autistas.stats.mixin;

import com.autistas.stats.Categoria;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Redirect;
import yesman.epicfight.client.gui.screen.SkillBookScreen;
import yesman.epicfight.skill.Skill;
import yesman.epicfight.skill.SkillCategories;
import yesman.epicfight.skill.SkillCategory;

/** El libro elige el dibujo del marco segun la categoria: la quinta comprobacion es la de las pasivas. Solo es aspecto, por eso es opcional. */
@Mixin(value = SkillBookScreen.class, remap = false)
abstract class LibroMixin {
    @Redirect(method = "render(Lnet/minecraft/client/gui/GuiGraphics;IIFZ)V", require = 0, at = @At(value = "INVOKE", target = "Lyesman/epicfight/skill/Skill;getCategory()Lyesman/epicfight/skill/SkillCategory;", ordinal = 4))
    private SkillCategory autistas$marco(Skill s) { SkillCategory c = s.getCategory(); return c == Categoria.DODGE_PARRY_REWARD ? SkillCategories.PASSIVE : c; }
}
