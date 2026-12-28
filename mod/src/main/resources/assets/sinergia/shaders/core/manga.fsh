#version 150

uniform sampler2D Sampler0;

in vec4 tinte;
in vec2 uv;
in float luz;

out vec4 fragColor;

void main() {
    vec4 c = texture(Sampler0, uv);
    if (c.a < 0.1) discard;
    if (tinte.r + tinte.g + tinte.b < 2.99) { fragColor = vec4(tinte.rgb, 1.0); return; }   // silueta del contorno
    float gris = dot(c.rgb, vec3(0.3, 0.59, 0.11));
    // escalona solo la luz: por canal cambiaria el tono de la piel
    vec3 color = clamp(mix(vec3(gris), c.rgb, 1.15) * (ceil(gris * 6.0) / 6.0 + 0.06) / max(gris, 0.02), 0.0, 1.0) * vec3(1.0, 0.985, 0.95);
    float sombra = clamp(0.62 - luz * 0.75, 0.0, 0.8);                                      // trama de puntos segun la luz
    vec2 p = mat2(0.7071, -0.7071, 0.7071, 0.7071) * gl_FragCoord.xy / 5.0;
    float punto = length(fract(p) - 0.5);
    fragColor = vec4(punto < sqrt(sombra) * 0.6 ? color * 0.12 : color, 1.0);
}
