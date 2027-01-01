package com.autistas.stats;

import java.util.Arrays;
import java.util.List;
import java.util.Objects;
import java.util.UUID;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.ai.attributes.Attribute;
import net.minecraftforge.registries.ForgeRegistries;

/** Cada stat multiplica uno o varios atributos. El orden es el de la pantalla y el de la red: los nuevos, siempre al final. */
public enum Stat {
    VIDA("vida", 0xFFE0524D, "minecraft:generic.max_health"),
    STAMINA("stamina", 0xFFE9C34A, "epicfight:staminar"),
    RECUPERACION("recuperacion", 0xFF5CD6B8, "epicfight:stamina_regen"),
    FUERZA("fuerza", 0xFFE08A3C, "minecraft:generic.attack_damage"),
    IMPACTO("impacto", 0xFFB48CF0, "epicfight:impact", "epicfight:offhand_impact"),
    /** Reparte el dano recibido (StatsMod.herir): el juego no pasa de 30 de armadura, asi que multiplicarla no llegaria al aumento. */
    DEFENSA("defensa", 0xFF7FA9D8, "epicfight:stun_armor");

    public static final Stat[] TODOS = values();
    public final String id;
    public final int color;
    final UUID uuid;
    private final String[] atributos;

    Stat(String id, int color, String... atributos) {
        this.id = id;
        this.color = color;
        this.atributos = atributos;
        this.uuid = UUID.nameUUIDFromBytes(("autistas_stats:" + id).getBytes(java.nio.charset.StandardCharsets.UTF_8));
    }

    List<Attribute> atributos() {
        return Arrays.stream(atributos).map(a -> ForgeRegistries.ATTRIBUTES.getValue(new ResourceLocation(a))).filter(Objects::nonNull).toList();
    }

    static Stat de(String id) { return Arrays.stream(TODOS).filter(s -> s.id.equals(id)).findFirst().orElse(null); }
}
