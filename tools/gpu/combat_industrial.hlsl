cbuffer Camera : register(b0, space1) {
    float4 originPitch;
    float4 headingFocal;
    float4 presentation;
    float4 grade;
};
struct Vertex {
    float3 world : TEXCOORD0;
    float3 uvLayer : TEXCOORD1;
};
struct Varying {
    float4 clip : SV_Position;
    float3 uvLayer : TEXCOORD0;
    float distance : TEXCOORD1;
    nointerpolation float encode : TEXCOORD2;
    nointerpolation float flash : TEXCOORD3;
    float3 flashOffset : TEXCOORD4;
    nointerpolation float2 settings : TEXCOORD5;
    float elevation : TEXCOORD6;
    nointerpolation float4 grading : TEXCOORD7;
};
Varying VSMain(Vertex v) {
    float3 rel = v.world - originPitch.xyz;
    float depth = dot(rel.xy, headingFocal.xy);
    float right = dot(rel.xy, float2(-headingFocal.y, headingFocal.x));
    Varying p;
    p.clip = float4(right * headingFocal.z,
                   (rel.z - originPitch.w * depth) * headingFocal.w,
                   (depth - 0.125) * (80.0 / 79.875), depth);
    p.uvLayer = v.uvLayer;
    p.distance = depth;
    p.encode = presentation.x;
    p.flash = presentation.y;
    p.settings = presentation.zw;
    p.elevation = v.world.z;
    p.grading = grade;
    p.flashOffset = float3(right, rel.z, depth - 0.85);
    return p;
}
Texture2DArray<float4> surfaces : register(t0, space2);
SamplerState surfaceSampler : register(s0, space2);
float4 PSMain(Varying p) : SV_Target0 {
    float3 albedo = surfaces.Sample(surfaceSampler, p.uvLayer).rgb;
    float shade = max(0.28, 1.0 / (1.0 + max(0.0,p.distance) * 0.10));
    shade *= p.settings.y;
    if (p.settings.x > 0.0 && p.uvLayer.z < 6.0) {
        // Contact-darkening at the foot of walls and doors.
        shade *= lerp(0.63, 1.0, smoothstep(0.0, 0.32, p.elevation));
    }
    float nearLight = saturate(1.0 - length(p.flashOffset * float3(1.6, 0.95, 0.57)) / 1.9);
    float3 litColor = saturate(albedo * shade + p.flash * nearLight * nearLight * float3(.13,.064,.026));
    litColor = lerp(litColor, dot(litColor,float3(0.2126,0.7152,0.0722)).xxx, p.grading.x);
    litColor = saturate(litColor * (1.0 - 0.22*p.grading.y)
        + float3(0.15,0.009,0.014)*p.grading.y + lerp(float3(0.041,0.014,0.087), p.grading.w >= 0.0 ? float3(0.08,0.05,0.015) : float3(0.017,0.05,0.095), abs(p.grading.w))*p.grading.z);
    float3 encoded = lerp(12.92 * litColor, 1.055 * pow(litColor,1.0/2.4)-0.055, step(0.0031308,litColor));
    return float4(lerp(litColor,encoded,p.encode),1);
}
