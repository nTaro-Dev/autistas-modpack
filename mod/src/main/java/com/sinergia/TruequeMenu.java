package com.sinergia;

import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.world.Container;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.SimpleMenuProvider;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.ClickType;
import net.minecraft.world.inventory.MenuType;
import net.minecraft.world.inventory.Slot;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;

/** Trueque entre dos jugadores: a la izquierda tu oferta, a la derecha la del otro, abajo la confirmacion. */
public class TruequeMenu extends AbstractContainerMenu {
    private static final int FILAS = 5, BOTON = 36, INVENTARIO = 45, SEGURO = 20;

    /** Estado compartido por los dos menus. */
    public static final class Trato {
        final ServerPlayer[] jugador;
        final SimpleContainer[] oferta = {nueva(), nueva()};
        final boolean[] listo = new boolean[2];
        final TruequeMenu[] menu = new TruequeMenu[2];
        int bloqueadoHasta;
        boolean terminado;

        public Trato(ServerPlayer a, ServerPlayer b) { jugador = new ServerPlayer[] {a, b}; }

        private SimpleContainer nueva() {
            return new SimpleContainer(16) {
                @Override
                public void setChanged() { super.setChanged(); cambio(); }
            };
        }

        /** Si algo cambia, nadie sigue confirmado y hay un segundo de espera: evita el cambiazo de ultimo momento. */
        private void cambio() {
            if (terminado) return;
            listo[0] = listo[1] = false;
            bloqueadoHasta = jugador[0].server.getTickCount() + SEGURO;
            pintar();
        }

        void pintar() { for (TruequeMenu m : menu) if (m != null) m.pintarEstado(); }

        void cerrar(boolean hecho) {
            if (terminado) return;
            terminado = true;
            for (int i = 0; i < 2; i++) for (int s = 0; s < 16; s++) {
                ItemStack pila = oferta[i].removeItemNoUpdate(s);
                if (!pila.isEmpty()) jugador[hecho ? 1 - i : i].getInventory().placeItemBackInInventory(pila);
            }
            for (int i = 0; i < 2; i++) {
                ServerPlayer p = jugador[i];
                if (p.containerMenu == menu[i]) p.closeContainer();
                if (hecho) p.playNotifySound(SoundEvents.PLAYER_LEVELUP, p.getSoundSource(), 0.5f, 1.2f);
                if (hecho) Social.info(p, "Trueque completado."); else Social.aviso(p, "Trueque cancelado. Tus objetos volvieron a ti.");
            }
        }
    }

    private final Trato trato;
    private final int yo;
    private final SimpleContainer adornos = new SimpleContainer(FILAS * 9);

    public TruequeMenu(int id, Inventory inv, Trato trato, int yo) {
        super(MenuType.GENERIC_9x5, id);
        this.trato = trato;
        this.yo = yo;
        for (int f = 0; f < FILAS; f++) for (int c = 0; c < 9; c++) {
            int x = 8 + c * 18, y = 18 + f * 18;
            if (f < 4 && c < 4) addSlot(new Slot(trato.oferta[yo], f * 4 + c, x, y));
            else if (f < 4 && c > 4) addSlot(new Fijo(trato.oferta[1 - yo], f * 4 + c - 5, x, y));
            else addSlot(new Fijo(adornos, f * 9 + c, x, y));
        }
        for (int f = 0; f < 3; f++) for (int c = 0; c < 9; c++) addSlot(new Slot(inv, 9 + f * 9 + c, 8 + c * 18, 104 + f * 18));
        for (int c = 0; c < 9; c++) addSlot(new Slot(inv, c, 8 + c * 18, 162));
        trato.menu[yo] = this;
        pintarEstado();
    }

    static void abrir(ServerPlayer a, ServerPlayer b) {
        if (a.containerMenu instanceof TruequeMenu || b.containerMenu instanceof TruequeMenu) { Social.aviso(b, "Uno de los dos ya está en un trueque."); return; }
        Trato t = new Trato(a, b);
        a.openMenu(new SimpleMenuProvider((id, inv, p) -> new TruequeMenu(id, inv, t, 0), Component.literal("Trueque con " + b.getGameProfile().getName())));
        b.openMenu(new SimpleMenuProvider((id, inv, p) -> new TruequeMenu(id, inv, t, 1), Component.literal("Trueque con " + a.getGameProfile().getName())));
    }

    /** Hueco que solo se mira. */
    private static class Fijo extends Slot {
        Fijo(Container c, int i, int x, int y) { super(c, i, x, y); }
        @Override public boolean mayPlace(ItemStack s) { return false; }
        @Override public boolean mayPickup(Player p) { return false; }
    }

    private static ItemStack panel(Item item, String texto, ChatFormatting color) {
        return new ItemStack(item).setHoverName(Component.literal(texto).withStyle(s -> s.withItalic(false).withColor(color)));
    }

    private void pintarEstado() {
        for (int f = 0; f < 4; f++) adornos.setItem(f * 9 + 4, panel(Items.BLACK_STAINED_GLASS_PANE, " ", ChatFormatting.BLACK));
        for (int c = 0; c < 4; c++) {
            adornos.setItem(BOTON + c, trato.listo[yo] ? panel(Items.LIME_CONCRETE, "Aceptaste. Clic para retirar", ChatFormatting.GREEN)
                    : panel(Items.RED_CONCRETE, "Clic para aceptar el trueque", ChatFormatting.RED));
            adornos.setItem(BOTON + 5 + c, trato.listo[1 - yo] ? panel(Items.LIME_CONCRETE, "El otro jugador aceptó", ChatFormatting.GREEN)
                    : panel(Items.GRAY_CONCRETE, "El otro jugador aún no acepta", ChatFormatting.GRAY));
        }
        adornos.setItem(BOTON + 4, panel(Items.BARRIER, "Cancelar", ChatFormatting.RED));
    }

    @Override
    public void clicked(int i, int boton, ClickType tipo, Player quien) {
        if (trato.terminado) return;
        if (i >= BOTON && i < INVENTARIO) {
            if (i == BOTON + 4) trato.cerrar(false);
            else if (i < BOTON + 4) confirmar();
            return;
        }
        super.clicked(i, boton, tipo, quien);
    }

    public void confirmar() {
        ServerPlayer p = trato.jugador[yo];
        if (p.server.getTickCount() < trato.bloqueadoHasta) { Social.aviso(p, "La oferta acaba de cambiar: revísala y acepta de nuevo."); return; }
        trato.listo[yo] = !trato.listo[yo];
        trato.pintar();
        if (trato.listo[0] && trato.listo[1]) trato.cerrar(true);
    }

    public void cancelar() { trato.cerrar(false); }

    @Override
    public boolean canTakeItemForPickAll(ItemStack s, Slot slot) { return !(slot instanceof Fijo); }

    @Override
    public ItemStack quickMoveStack(Player p, int i) {
        Slot slot = slots.get(i);
        if (!slot.hasItem() || slot instanceof Fijo) return ItemStack.EMPTY;
        ItemStack pila = slot.getItem(), antes = pila.copy();
        if (i < INVENTARIO) moveItemStackTo(pila, INVENTARIO, INVENTARIO + 36, true);
        else for (int f = 0; f < 4 && !pila.isEmpty(); f++) moveItemStackTo(pila, f * 9, f * 9 + 4, false);
        if (pila.getCount() == antes.getCount()) return ItemStack.EMPTY;
        if (pila.isEmpty()) slot.set(ItemStack.EMPTY); else slot.setChanged();
        return ItemStack.EMPTY;
    }

    @Override
    public boolean stillValid(Player p) { return !trato.terminado && trato.jugador[0].isAlive() && trato.jugador[1].isAlive(); }

    @Override
    public void removed(Player p) {
        super.removed(p);
        trato.cerrar(false);
    }
}
