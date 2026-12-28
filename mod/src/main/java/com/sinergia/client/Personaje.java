package com.sinergia.client;

import com.mojang.authlib.Agent;
import com.mojang.authlib.GameProfile;
import com.mojang.authlib.ProfileLookupCallback;
import com.mojang.authlib.minecraft.MinecraftProfileTexture;
import com.mojang.authlib.yggdrasil.YggdrasilAuthenticationService;
import com.mojang.blaze3d.systems.RenderSystem;
import com.mojang.blaze3d.vertex.DefaultVertexFormat;
import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.blaze3d.vertex.VertexFormat;
import com.mojang.math.Axis;
import java.util.function.Function;
import net.minecraft.Util;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.model.PlayerModel;
import net.minecraft.client.model.geom.ModelLayers;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.player.AbstractClientPlayer;
import net.minecraft.client.renderer.LightTexture;
import net.minecraft.client.renderer.MultiBufferSource;
import net.minecraft.client.renderer.RenderType;
import net.minecraft.client.renderer.ShaderInstance;
import net.minecraft.client.renderer.texture.OverlayTexture;
import net.minecraft.client.renderer.texture.TextureAtlas;
import net.minecraft.client.resources.DefaultPlayerSkin;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.HumanoidArm;
import net.minecraft.world.item.ItemDisplayContext;
import net.minecraft.world.item.ItemStack;

/** El jugador con su propia skin, posado y dibujado con tinta y trama (shader sinergia:manga) para la intro y el menu. */
final class Personaje {
    enum Pose {
        ESPADA(48, 80, 0), MAGIA(22, 30, 0), MAQUINA(0, 70, 0);

        final float x, y, z;   // giro del arma en la mano: enseña la hoja de lado y no de canto

        Pose(float x, float y, float z) { this.x = x; this.y = y; this.z = z; }
    }

    static ShaderInstance shader;
    private static final Function<ResourceLocation, RenderType> TINTA = Util.memoize(Tipos::manga);
    private static ResourceLocation skin;
    private static boolean fino;
    private static PlayerModel<AbstractClientPlayer> modelo;

    private Personaje() {}

    /** RenderType.create y sus estados son protegidos. */
    private abstract static class Tipos extends RenderType {
        private Tipos() { super(null, null, null, 0, false, false, null, null); }

        static RenderType manga(ResourceLocation textura) {
            return create("sinergia_manga", DefaultVertexFormat.NEW_ENTITY, VertexFormat.Mode.QUADS, 1536, false, false, CompositeState.builder()
                    .setShaderState(new ShaderStateShard(() -> shader)).setTextureState(new TextureStateShard(textura, false, false)).setCullState(NO_CULL).createCompositeState(false));
        }
    }

    /** Empieza con la skin por defecto y la cambia en cuanto llega la de la cuenta. */
    private static void cargarSkin() {
        Minecraft mc = Minecraft.getInstance();
        GameProfile yo = mc.getUser().getGameProfile();
        skin = DefaultPlayerSkin.getDefaultSkin(yo.getId());
        fino = DefaultPlayerSkin.getSkinModelName(yo.getId()).equals("slim");
        if (yo.getId().version() == 4) { pedir(yo); return; }
        // Cuenta no premium: se busca por nombre, igual que hace el mod de skins del servidor.
        Util.backgroundExecutor().execute(() -> new YggdrasilAuthenticationService(mc.getProxy()).createProfileRepository()
                .findProfilesByNames(new String[] {yo.getName()}, Agent.MINECRAFT, new ProfileLookupCallback() {
                    @Override public void onProfileLookupSucceeded(GameProfile p) { pedir(p); }
                    @Override public void onProfileLookupFailed(GameProfile p, Exception e) {}   // sin skin publica: queda la de por defecto
                }));
    }

    private static void pedir(GameProfile p) {
        Minecraft.getInstance().getSkinManager().registerSkins(p, (tipo, textura, datos) -> {
            if (tipo != MinecraftProfileTexture.Type.SKIN) return;
            skin = textura;
            fino = "slim".equals(datos.getMetadata("model"));
            modelo = null;
        }, false);
    }

    /** Dibuja al personaje con los pies en (x, y) y un alto aproximado de cuerpo en pixeles de interfaz. */
    static void dibujar(GuiGraphics g, float x, float y, float alto, float giro, Pose pose) {
        if (shader == null) return;
        if (skin == null) cargarSkin();
        if (modelo == null) {
            modelo = new PlayerModel<>(Minecraft.getInstance().getEntityModels().bakeLayer(fino ? ModelLayers.PLAYER_SLIM : ModelLayers.PLAYER), fino);
            modelo.young = false;
        }
        ItemStack arma = posar(pose);
        float e = alto / 2;   // el modelo mide dos bloques
        g.flush();
        MultiBufferSource.BufferSource b = g.bufferSource();
        PoseStack p = g.pose();
        p.pushPose();
        p.translate(x, y - e * 1.5f, 400);
        float grosor = Math.max(1, alto / 130);
        for (int capa = 2; capa > 0; capa--) for (int i = 0; i < 8; i++) {   // contorno: borde de papel y, encima, borde de tinta
            double a = Math.PI * i / 4;
            float d = capa == 2 ? grosor * 2.2f : grosor * 1.3f, c = capa == 2 ? 1 : 0;
            p.pushPose();
            p.translate(Math.cos(a) * d, Math.sin(a) * d, -160 * capa);
            cuerpo(p, b, e, giro, pose, arma, 0.95f * c, 0.937f * c, 0.9f * c);
            p.popPose();
        }
        cuerpo(p, b, e, giro, pose, arma, 1, 1, 1);
        p.popPose();
        b.endBatch();
        RenderSystem.clear(256, Minecraft.ON_OSX);   // GL_DEPTH_BUFFER_BIT: lo que se dibuje despues va encima
    }

    private static void cuerpo(PoseStack p, MultiBufferSource b, float e, float giro, Pose pose, ItemStack arma, float r, float v, float a) {
        p.pushPose();
        p.scale(e, e, e);
        p.mulPose(Axis.YP.rotationDegrees(180 + giro));   // el modelo mira hacia -Z y la interfaz se ve desde +Z
        modelo.renderToBuffer(p, b.getBuffer(TINTA.apply(skin)), LightTexture.FULL_BRIGHT, OverlayTexture.NO_OVERLAY, r, v, a, 1);
        modelo.translateToHand(HumanoidArm.RIGHT, p);
        p.mulPose(Axis.XP.rotationDegrees(-90));
        p.mulPose(Axis.YP.rotationDegrees(180));
        p.translate(1 / 16f, 0.125f, -0.625f);
        p.mulPose(Axis.XP.rotationDegrees(pose.x));
        p.mulPose(Axis.ZP.rotationDegrees(pose.z));
        p.mulPose(Axis.YP.rotationDegrees(pose.y));
        // El contorno tambien rodea el arma: se tinen sus vertices. Los objetos usan el atlas de bloques.
        MultiBufferSource tinta = tipo -> r == 1 ? b.getBuffer(TINTA.apply(TextureAtlas.LOCATION_BLOCKS)) : new Silueta(b.getBuffer(TINTA.apply(TextureAtlas.LOCATION_BLOCKS)), r, v, a);
        Minecraft.getInstance().getItemRenderer().renderStatic(arma, ItemDisplayContext.THIRD_PERSON_RIGHT_HAND, LightTexture.FULL_BRIGHT, OverlayTexture.NO_OVERLAY, p, tinta, null, 0);
        p.popPose();
    }

    private static void rotar(ModelPart m, float x, float y, float z) { m.setRotation((float) Math.toRadians(x), (float) Math.toRadians(y), (float) Math.toRadians(z)); }

    private static ItemStack posar(Pose pose) {
        PlayerModel<?> m = modelo;
        rotar(m.body, 0, 0, 0);
        switch (pose) {
            case ESPADA -> { rotar(m.head, 4, -18, 0); rotar(m.rightArm, -58, 26, 6); rotar(m.leftArm, 14, 0, -20); rotar(m.rightLeg, 16, 6, 4); rotar(m.leftLeg, -20, -6, -5); }
            case MAGIA -> { rotar(m.head, -4, 10, 0); rotar(m.rightArm, -72, 40, 8); rotar(m.leftArm, -98, -22, -14); rotar(m.rightLeg, 4, 6, 4); rotar(m.leftLeg, -6, -6, -5); }
            case MAQUINA -> { rotar(m.head, 4, 22, 0); rotar(m.rightArm, -40, 0, 14); rotar(m.leftArm, 18, 0, -22); rotar(m.rightLeg, -24, 0, 3); rotar(m.leftLeg, 22, 0, -4); }
        }
        m.hat.copyFrom(m.head); m.jacket.copyFrom(m.body);
        m.rightSleeve.copyFrom(m.rightArm); m.leftSleeve.copyFrom(m.leftArm);
        m.rightPants.copyFrom(m.rightLeg); m.leftPants.copyFrom(m.leftLeg);
        return switch (pose) {
            case ESPADA -> objeto("epicfight:netherite_greatsword", "netherite_sword");
            case MAGIA -> objeto("irons_spellbooks:blood_staff", "blaze_rod");
            case MAQUINA -> objeto("buildcraftcore:wrench", "netherite_pickaxe");
        };
    }

    private static ItemStack objeto(String id, String vanilla) {
        return new ItemStack(BuiltInRegistries.ITEM.getOptional(new ResourceLocation(id)).orElseGet(() -> BuiltInRegistries.ITEM.get(new ResourceLocation(vanilla))));
    }
}
