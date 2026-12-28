package com.sinergia.client;

import com.mojang.blaze3d.vertex.VertexConsumer;

/** Cambia el color de cada vertice por uno fijo: sirve para la silueta del contorno. */
record Silueta(VertexConsumer v, float r, float g, float b) implements VertexConsumer {
    @Override public VertexConsumer vertex(double x, double y, double z) { v.vertex(x, y, z); return this; }
    @Override public VertexConsumer color(int cr, int cg, int cb, int ca) { v.color(r, g, b, 1f); return this; }
    @Override public VertexConsumer uv(float u, float w) { v.uv(u, w); return this; }
    @Override public VertexConsumer overlayCoords(int u, int w) { v.overlayCoords(u, w); return this; }
    @Override public VertexConsumer uv2(int u, int w) { v.uv2(u, w); return this; }
    @Override public VertexConsumer normal(float x, float y, float z) { v.normal(x, y, z); return this; }
    @Override public void endVertex() { v.endVertex(); }
    @Override public void defaultColor(int cr, int cg, int cb, int ca) { v.defaultColor(cr, cg, cb, ca); }
    @Override public void unsetDefaultColor() { v.unsetDefaultColor(); }
}
