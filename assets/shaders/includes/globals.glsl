#extension GL_EXT_buffer_reference : require


layout(std140, set = 0, binding = 1) readonly uniform GlobalUbo {
    // ui
    mat4 uiProj;
    float pixelScale;

    // global camera
    mat4 camProj;
    mat4 camView;
    mat4 camViewProj;
    mat4 camViewNoTranslation;

    // first person
    mat4 firstPersonProj;

    // world
    vec4 sunAzimutyColor;
    vec4 skyColor;
    vec4 lightColor;
    vec4 darknessColor;
    vec4 ambientColor;

    vec4 cloudsColor;
    float cloudsDistance;
    float cloudsFogDensity;

    vec4 fogColor;
    float fogDistance;
    float fogDensity;
    uint fogEnable;

    float renderDistance;
} globalUbo;

struct ChunksInstanceData
{
    float fadeInEffect;
};

layout(buffer_reference, std430) readonly buffer ChunksInstanceBDA
{
    ChunksInstanceData data[];
};
