package com.autistas.stats;

import java.util.Locale;
import net.minecraft.nbt.CompoundTag;
import yesman.epicfight.api.data.reloader.SkillManager;
import yesman.epicfight.skill.Skill;
import yesman.epicfight.skill.SkillCategory;
import yesman.epicfight.skill.SkillSlot;

/** Las tres ranuras de pasivas de esquive y bloqueo. */
public enum Ranura implements SkillSlot {
    DODGE_PARRY_REWARD1, DODGE_PARRY_REWARD2, DODGE_PARRY_REWARD3;

    private final int id = SkillSlot.ENUM_MANAGER.assign(this);

    @Override public SkillCategory category() { return Categoria.DODGE_PARRY_REWARD; }
    @Override public int universalOrdinal() { return id; }

    /** Partidas de antes de estas ranuras: lleva a ellas las pasivas de esquive y bloqueo que estaban en las normales. Si no, Epic Fight las quitaria. */
    public static void mudar(CompoundTag t) {
        for (SkillSlot vieja : SkillSlot.ENUM_MANAGER.universalValues()) {
            String k = vieja.toString().toLowerCase(Locale.ROOT);
            if (vieja.category() == Categoria.DODGE_PARRY_REWARD || !t.m_128425_(k, 8)) continue;
            Skill s = SkillManager.getSkill(t.m_128461_(k));
            if (s == null || s.getCategory() != Categoria.DODGE_PARRY_REWARD) continue;
            String valor = t.m_128461_(k);
            t.m_128473_(k);
            for (Ranura r : values()) {
                String n = r.toString().toLowerCase(Locale.ROOT);
                if (t.m_128425_(n, 8)) continue;
                t.m_128359_(n, valor);
                break;
            }
        }
    }
}
