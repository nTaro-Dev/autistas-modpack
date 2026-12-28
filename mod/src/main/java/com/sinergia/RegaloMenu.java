package com.sinergia;

import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.SimpleMenuProvider;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.ChestMenu;
import net.minecraft.world.inventory.ClickType;
import net.minecraft.world.inventory.MenuType;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;

/** Abre tu inventario: clic izquierdo regala la pila entera, clic derecho una unidad. */
public class RegaloMenu extends ChestMenu {
    private final ServerPlayer destino;

    public RegaloMenu(int id, Inventory inv, ServerPlayer destino, SimpleContainer cabecera) {
        super(MenuType.GENERIC_9x1, id, inv, cabecera, 1);
        this.destino = destino;
    }

    static void abrir(ServerPlayer yo, ServerPlayer destino) {
        SimpleContainer c = new SimpleContainer(9);
        for (int i = 0; i < 9; i++) c.setItem(i, new ItemStack(Items.BLACK_STAINED_GLASS_PANE).setHoverName(Component.literal(" ")));
        c.setItem(4, SelectorMenu.cabeza(destino));
        yo.openMenu(new SimpleMenuProvider((id, inv, p) -> new RegaloMenu(id, inv, destino, c),
                Component.literal("Regalar a " + destino.getGameProfile().getName())));
        Social.info(yo, "Clic izquierdo: regala la pila. Clic derecho: regala una unidad.");
    }

    @Override
    public void clicked(int indice, int boton, ClickType tipo, Player quien) {
        // Nunca se llama a super: ningun clic mueve objetos salvo el regalo. El cliente se resincroniza siempre.
        if (tipo == ClickType.PICKUP && indice >= 9 && indice < slots.size() && slots.get(indice).hasItem() && quien instanceof ServerPlayer yo)
            regalar(yo, slots.get(indice).getItem(), boton == 1);
        sendAllDataToRemote();
    }

    private void regalar(ServerPlayer yo, ItemStack pila, boolean uno) {
        if (destino.hasDisconnected() || !destino.isAlive()) {
            Social.aviso(yo, "Ese jugador ya no está disponible.");
            yo.closeContainer();
            return;
        }
        ItemStack copia = pila.copyWithCount(uno ? 1 : pila.getCount());
        Component nombre = copia.getDisplayName();
        Inventory inv = destino.getInventory();
        if (inv.getFreeSlot() == -1 && inv.getSlotWithRemainingSpace(copia) == -1) {
            Social.aviso(yo, "El inventario de " + destino.getGameProfile().getName() + " está lleno.");
            return;
        }
        int antes = copia.getCount();
        inv.add(copia);
        int dados = antes - copia.getCount();
        if (dados == 0) return;
        pila.shrink(dados);
        yo.getInventory().setChanged();
        destino.displayClientMessage(Component.literal("» " + yo.getGameProfile().getName() + " te regaló " + dados + "× ").withStyle(ChatFormatting.WHITE).append(nombre), false);
        destino.playNotifySound(SoundEvents.PLAYER_LEVELUP, destino.getSoundSource(), 0.4f, 1.6f);
        yo.playNotifySound(SoundEvents.ITEM_PICKUP, yo.getSoundSource(), 0.6f, 1f);
    }

    @Override
    public ItemStack quickMoveStack(Player p, int slot) { return ItemStack.EMPTY; }
}
