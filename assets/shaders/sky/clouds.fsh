#version 460 core

#include "../includes/globals.glsl"
#include "../includes/utils.glsl"


layout(location = 0) in vec3 Normal;
layout(location = 1) in vec2 FogResult;



layout(location = 0) out vec4 FragColor;

void main()
{
    float shading = calculateShading2(Normal);

    FragColor = vec4(globalUbo.cloudsColor.rgb * shading, 0.8);
    FragColor.a = min(0.8, mix(0.0, FragColor.a, FogResult.x));
    FragColor.a = min(0.8, mix(0.0, FragColor.a, FogResult.y));
}
