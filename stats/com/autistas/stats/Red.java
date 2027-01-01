package com.autistas.stats;

import com.autistas.stats.client.Cliente;
import java.util.Optional;
import java.util.function.Supplier;
import net.minecraft.network.FriendlyByteBuf;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerPlayer;
import net.minecraftforge.network.NetworkDirection;
import net.minecraftforge.network.NetworkEvent;
import net.minecraftforge.network.NetworkRegistry;
import net.minecraftforge.network.PacketDistributor;
import net.minecraftforge.network.simple.SimpleChannel;

/** El canal es obligatorio en los dos lados: sin este mod las ranuras de Epic Fight no coincidirian. */
public final class Red {
    private static final String VERSION = "1";
    private static final SimpleChannel CANAL = NetworkRegistry.newSimpleChannel(new ResourceLocation(StatsMod.ID, "red"), () -> VERSION, VERSION::equals, VERSION::equals);

    record Niv(int[] niveles) {}
    record Subir(int stat, int veces) {}

    private Red() {}

    static void registrar() {
        CANAL.registerMessage(0, Niv.class, (m, b) -> b.m_130089_(m.niveles), b -> new Niv(b.m_130116_(64)), Red::niveles, Optional.of(NetworkDirection.PLAY_TO_CLIENT));
        CANAL.registerMessage(1, Subir.class, Red::escribir, b -> new Subir(b.readByte(), b.readByte()), Red::subir, Optional.of(NetworkDirection.PLAY_TO_SERVER));
    }

    private static void escribir(Subir m, FriendlyByteBuf b) { b.writeByte(m.stat); b.writeByte(m.veces); }

    private static void niveles(Niv m, Supplier<NetworkEvent.Context> c) {
        c.get().enqueueWork(() -> Cliente.recibir(m.niveles));
        c.get().setPacketHandled(true);
    }

    private static void subir(Subir m, Supplier<NetworkEvent.Context> c) {
        c.get().enqueueWork(() -> {
            ServerPlayer p = c.get().getSender();
            if (p != null && p.m_6084_() && m.stat >= 0 && m.stat < Stat.TODOS.length) Niveles.subir(p, Stat.TODOS[m.stat], Math.max(1, Math.min(10, m.veces)));
        });
        c.get().setPacketHandled(true);
    }

    static void enviar(ServerPlayer p) { if (p.f_8906_ != null) CANAL.send(PacketDistributor.PLAYER.with(() -> p), new Niv(Niveles.todos(p))); }

    /** Desde la pantalla del cliente. */
    public static void pedirSubir(Stat s, int veces) { CANAL.sendToServer(new Subir(s.ordinal(), veces)); }
}
