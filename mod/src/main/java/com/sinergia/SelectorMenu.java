package com.sinergia;

import java.util.List;
import java.util.function.BiConsumer;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.SimpleMenuProvider;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.ChestMenu;
import net.minecraft.world.inventory.ClickType;
import net.minecraft.world.inventory.MenuType;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;

/** Cabezas de los jugadores conectados: un clic elige a quien aplicar la accion. shortcut: muestra 54 jugadores, paginar si el servidor crece. */
class SelectorMenu extends ChestMenu {
    private final List<ServerPlayer> jugadores;
    private final BiConsumer<ServerPlayer, ServerPlayer> accion;

    private SelectorMenu(int id, Inventory inv, List<ServerPlayer> jugadores, SimpleContainer cabezas, BiConsumer<ServerPlayer, ServerPlayer> accion) {
        super(MenuType.GENERIC_9x6, id, inv, cabezas, 6);
        this.jugadores = jugadores;
        this.accion = accion;
    }

    static void abrir(ServerPlayer yo, BiConsumer<ServerPlayer, ServerPlayer> accion) {
        List<ServerPlayer> otros = yo.server.getPlayerList().getPlayers().stream().filter(p -> p != yo).limit(54).toList();
        if (otros.isEmpty()) { Social.aviso(yo, "No hay nadie más conectado."); return; }
        SimpleContainer c = new SimpleContainer(54);
        for (int i = 0; i < otros.size(); i++) c.setItem(i, cabeza(otros.get(i)));
        yo.openMenu(new SimpleMenuProvider((id, inv, p) -> new SelectorMenu(id, inv, otros, c, accion), Component.literal("Elige un jugador")));
    }

    static ItemStack cabeza(ServerPlayer p) {
        ItemStack s = new ItemStack(Items.PLAYER_HEAD);
        s.getOrCreateTag().put("SkullOwner", net.minecraft.nbt.NbtUtils.writeGameProfile(new net.minecraft.nbt.CompoundTag(), p.getGameProfile()));
        return s.setHoverName(Component.literal(p.getGameProfile().getName()).withStyle(st -> st.withItalic(false).withColor(ChatFormatting.WHITE)));
    }

    @Override
    public void clicked(int slot, int boton, ClickType tipo, Player quien) {
        sendAllDataToRemote();
        if (slot < 0 || slot >= jugadores.size() || !(quien instanceof ServerPlayer yo)) return;
        ServerPlayer otro = jugadores.get(slot);
        yo.closeContainer();
        if (otro.hasDisconnected()) Social.aviso(yo, "Ese jugador ya no está conectado.");
        else accion.accept(yo, otro);
    }

    @Override
    public ItemStack quickMoveStack(Player p, int slot) { return ItemStack.EMPTY; }
}
