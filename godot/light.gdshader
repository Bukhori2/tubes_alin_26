shader_type canvas_item;
render_mode unshaded;

vec3 excess_light(vec3 c) {
    return max(c - vec3(0.76), vec3(0.0));
}

void fragment() {
    vec4 ink = texture(TEXTURE, UV);
    vec2 dx = vec2(TEXTURE_PIXEL_SIZE.x, 0.0);
    vec2 dy = vec2(0.0, TEXTURE_PIXEL_SIZE.y);
    vec3 bloom = excess_light(texture(TEXTURE, UV + dx).rgb)
               + excess_light(texture(TEXTURE, UV - dx).rgb)
               + excess_light(texture(TEXTURE, UV + dy).rgb)
               + excess_light(texture(TEXTURE, UV - dy).rgb);
    COLOR = vec4(ink.rgb + 0.13 * bloom, ink.a);
}
