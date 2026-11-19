#version 460 core

#include "../includes/globals.glsl"


layout(location = 0) in float NormalY;

layout(location = 0) out vec4 FragColor;

void main()
{
    if (NormalY >= 0.1) {
        float yFac = min(1.0, pow(abs(NormalY) - 0.1, 0.75) * 3.5);

        FragColor.rgb = mix(globalUbo.fogColor.rgb, globalUbo.skyColor.rgb, yFac);
    }
    else {
        FragColor.rgb = globalUbo.fogColor.rgb;
    }

    FragColor.a = 1.0;
}
