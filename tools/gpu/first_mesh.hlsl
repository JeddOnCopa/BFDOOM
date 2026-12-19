struct Vertex {
    float3 position : TEXCOORD0;
    float3 normal : TEXCOORD1;
    float2 uv : TEXCOORD2;
    float2 flags : TEXCOORD3;
};
struct Varying {
    float4 position : SV_Position;
    float3 normal : TEXCOORD0;
    float2 uv : TEXCOORD1;
    nointerpolation float2 flags : TEXCOORD2;
};
Varying VSMain(Vertex v) {
    Varying p;
    p.position = float4(v.position, 1);
    p.normal = v.normal;
    p.uv = v.uv;
    p.flags = v.flags;
    return p;
}
Texture2D<float4> skin : register(t0, space2);
SamplerState skinSampler : register(s0, space2);
float4 PSMain(Varying p) : SV_Target0 {
    float3 albedo = skin.Sample(skinSampler, p.uv).rgb;
    float diffuse = max(0, dot(normalize(p.normal), normalize(float3(-0.45,0.60,-0.75))));
    float3 litColor = saturate(albedo * lerp(float3(1,1,1),float3(0.38,0.82,1),p.flags.x) * (0.38 + 0.62 * diffuse));
    float3 encoded = lerp(12.92 * litColor, 1.055 * pow(litColor, 1.0/2.4) - 0.055, step(0.0031308, litColor));
    return float4(lerp(litColor, encoded, p.flags.y), 1);
}
