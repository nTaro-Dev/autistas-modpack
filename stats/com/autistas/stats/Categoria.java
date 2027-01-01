package com.autistas.stats;

import net.minecraft.resources.ResourceLocation;
import yesman.epicfight.skill.SkillCategories;
import yesman.epicfight.skill.SkillCategory;

/** Categoria propia de las pasivas de Dodge Parry Reward: dejan de competir con las pasivas normales de Epic Fight. */
public enum Categoria implements SkillCategory {
    DODGE_PARRY_REWARD;

    private final int id = SkillCategory.ENUM_MANAGER.assign(this);

    @Override public boolean shouldSave() { return true; }
    @Override public boolean shouldSynchronize() { return true; }
    @Override public boolean learnable() { return true; }
    @Override public int universalOrdinal() { return id; }
    @Override public ResourceLocation bookIcon() { return SkillCategories.PASSIVE.bookIcon(); }
}
