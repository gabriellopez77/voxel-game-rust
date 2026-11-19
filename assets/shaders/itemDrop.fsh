#version 460 core

#include "includes/globalTextures.glsl"
#include "includes/utils.glsl"


layout(location = 0) in vec3 Normal;
layout(location = 1) in vec2 TexCoords;
layout(location = 2) in vec2 LightLevels;
layout(location = 3) in vec2 FogResult;
layout(location = 4) flat in uint TextureIdx;

layout(location = 0) out vec4 FragColor;

void main() {
    vec4 tex = bindlessTexture(TextureIdx, TexCoords);

    if (tex.a < 0.1f)
        discard;

    const float shadeFace = calculateShading(Normal);

    const vec3 lightColor = calculateLightColor(LightLevels);

    FragColor = vec4(tex.rgb * lightColor * shadeFace, tex.a);

    applyFog(FragColor.rgb, FogResult);
}
