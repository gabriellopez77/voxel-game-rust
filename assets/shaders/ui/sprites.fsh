#version 460 core

#include "../includes/globalTextures.glsl"


layout(location = 0) in vec2 TexCoords;
layout(location = 1) in vec4 Color;
layout(location = 2) in flat uint TextureIdx;

layout(location = 0) out vec4 FragColor;

void main()
{
    //vec2 pixelCoord = gl_FragCoord.xy;

    //if (pixelCoord.x < 500 || pixelCoord.x > 700 || pixelCoord.y < 400 || pixelCoord.y > 600) {
    //    discard;
    //}

    if (TextureIdx == INVALID_TEXTURE_IDX)
    {
        FragColor = Color;
    }
    else
    {
        vec4 tex = bindlessTexture(TextureIdx, TexCoords);

        if (tex.a < 0.1f)
            discard;

        FragColor = tex * Color;
    }
}
