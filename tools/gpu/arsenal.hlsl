cbuffer View : register(b0, space1) {
    float4 projection;
};
struct Vertex {
    float3 position : TEXCOORD0;
    float2 uv : TEXCOORD1;
    float4 material : TEXCOORD2;
};
struct Varying {
    float4 clip : SV_Position;
    float2 uv : TEXCOORD0;
    float4 material : TEXCOORD1;
    nointerpolation float linearOutput : TEXCOORD2;
};
Varying VSMain(Vertex v) {
    Varying p;
    float z = v.position.z;
    p.clip = float4(v.position.x * projection.x, -v.position.y * projection.y,
                   (z - 0.15) * (8.0 / 7.85), z);
    p.uv = v.uv;
    p.material = v.material;
    p.linearOutput = projection.z;
    return p;
}
Texture2D<float4> skin : register(t0, space2);
SamplerState skinSampler : register(s0, space2);
float4 PSMain(Varying p) : SV_Target0 {
    float3 rgb;
    if (p.material.w < 0.5) {
        rgb = saturate(skin.Sample(skinSampler, p.uv).rgb * p.material.x + p.material.y);
    } else {
        uint2 q = uint2(saturate(p.uv) * 12.0);
        uint grain = 0;
        uint kind = (uint)round(p.material.w);
        if (kind == 1) grain = (q.x * 3 ^ q.y * 7) & 3;
        if (kind == 2) grain = (q.x + (q.y >> 2)) & 3;
        if (kind == 3) grain = ((q.x & 1) << 1) | (q.y & 1);
        if (kind == 4) grain = (q.x ^ (q.y << 1)) & 3;
        rgb = saturate(p.material.xyz - (grain * 3 + (grain == 3)) / 255.0);
    }
    float3 decoded = lerp(rgb / 12.92, pow((rgb + 0.055) / 1.055, 2.4), step(0.04045, rgb));
    return float4(lerp(rgb, decoded, p.linearOutput), 1);
}
