#extension GL_EXT_nonuniform_qualifier : require

#define INVALID_TEXTURE_IDX (0xFFFFFFFF)


layout(set = 1, binding = 0) uniform sampler2D GLOBAL_TEXTURES[];

vec4 bindlessTexture(uint idx, vec2 uv)
{
    return texture(GLOBAL_TEXTURES[nonuniformEXT(idx)], uv);
}
