#include "globals.glsl"


vec2 calculateFogCustom(vec3 viewSpace, float distance, float density, float fog2Density)
{
    return vec2(
        exp(-pow(length(viewSpace) * distance, density)),
        exp(-pow(length(viewSpace) * distance, density * fog2Density))
    );
}

vec2 calculateFog(vec3 viewSpace)
{
    if (globalUbo.fogEnable == 0)
        return vec2(1.f);

    return calculateFogCustom(viewSpace, globalUbo.fogDistance, globalUbo.fogDensity, 0.15);
}

void applyFog(inout vec3 fragColor, vec2 fogResult)
{
    fragColor = mix(globalUbo.fogColor.rgb, fragColor, fogResult.x);
    fragColor = mix(globalUbo.fogColor.rgb, fragColor, fogResult.y);
}

vec3 calculateLightColor(vec2 lightLevels)
{
    // mixes darknessColor and ambientColor with sky light strength as factor
    const vec3 darknessAndAmbient = mix(globalUbo.darknessColor.rgb, globalUbo.ambientColor.rgb, lightLevels.y);

    // mixes ambient color and Light block color with light block strength as factor
    return mix(darknessAndAmbient, globalUbo.lightColor.rgb, lightLevels.x);
}

bool extractShadingValue(uint flags)
{
    const uint MASK = 0x4u;

    return bool((flags & MASK) >> 2);
}

float extractAoLevels(uint flags)
{
    const uint MASK = 0x3u;

    return float(flags & MASK) / 3.f;
}

vec2 extractLightLevels(uint lightLevels)
{
   	uint lightValues = uint(lightLevels);

    uint blockValue = lightValues >> 4;
    uint skyValue = lightValues & 0xF;

	return vec2(float(blockValue), float(skyValue)) / 15.f;
}

float calculateShading(vec3 normal)
{
    const float LIGHT_POWER = 0.6;
    const float AMBIENT_LIGHT_POWER = 0.4;

    const vec3 lightDir0 = vec3( 0.4f, 1.f,  0.6f);
    const vec3 lightDir1 = vec3(-0.4f, 1.f, -0.6f);

    float light0 = max(0.f, dot(lightDir0, normal));
    float light1 = max(0.f, dot(lightDir1, normal));

    return min(1.f, (light0 + light1) * LIGHT_POWER + AMBIENT_LIGHT_POWER);
}

float calculateShading2(vec3 normal)
{
    const float LIGHT_POWER = 0.6;
    const float AMBIENT_LIGHT_POWER = 0.4;

    const vec3 lightDir0 = vec3( 0.6f,  1.f,   0.8f);
    const vec3 lightDir1 = vec3(-0.6f, -0.4f, -0.8f);

    float light0 = max(0.f, dot(lightDir0, normal));
    float light1 = max(0.f, dot(lightDir1, normal));
    return min(1.f, (light0 + light1) * LIGHT_POWER + AMBIENT_LIGHT_POWER);
}

mat4 buildTransform(vec3 position, vec3 scale, vec3 rotation)
{
    mat4 scaleMatrix = mat4(
        scale.x, 0.0,      0.0,      0.0,
        0.0,     scale.y,  0.0,      0.0,
        0.0,     0.0,      scale.z,  0.0,
        0.0,     0.0,      0.0,      1.0
    );

    vec3 rad = rotation;
    vec3 s = sin(rad);
    vec3 c = cos(rad);

    mat4 rotX = mat4(
        1.0, 0.0,  0.0,  0.0,
        0.0, c.x,  s.x,  0.0,
        0.0, -s.x, c.x,  0.0,
        0.0, 0.0,  0.0,  1.0
    );

    mat4 rotY = mat4(
        c.y,  0.0, -s.y, 0.0,
        0.0,  1.0, 0.0,  0.0,
        s.y,  0.0, c.y,  0.0,
        0.0,  0.0, 0.0,  1.0
    );

    mat4 rotZ = mat4(
        c.z,  s.z,  0.0, 0.0,
        -s.z, c.z,  0.0, 0.0,
        0.0,  0.0,  1.0, 0.0,
        0.0,  0.0,  0.0, 1.0
    );

    mat4 rotationMatrix = rotY * rotX * rotZ;

    mat4 translationMatrix = mat4(
        1.0,           0.0,           0.0,           0.0,
        0.0,           1.0,           0.0,           0.0,
        0.0,           0.0,           1.0,           0.0,
        position.x,    position.y,    position.z,    1.0
    );

    return translationMatrix * rotationMatrix * scaleMatrix;
}
