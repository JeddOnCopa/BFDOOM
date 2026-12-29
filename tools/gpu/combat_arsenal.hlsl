cbuffer View : register(b0, space1) { float4 projection; float4 grade; };
struct Vertex {
    float3 position : TEXCOORD0;
    float2 uv : TEXCOORD1;
    float4 material : TEXCOORD2;
    float3 normal : TEXCOORD3;
};
struct Varying {
    float4 clip : SV_Position;
    float2 uv : TEXCOORD0;
    float4 material : TEXCOORD1;
    nointerpolation float linearOutput : TEXCOORD2;
    float3 normal : TEXCOORD3;
    float3 viewPosition : TEXCOORD4;
    nointerpolation float4 grading : TEXCOORD5;
};
Varying VSMain(Vertex v) {
    Varying p;
    float z = v.position.z;
    p.clip = float4(v.position.x * projection.x, -v.position.y * projection.y,
                   (z - 0.15) * (8.0 / 7.85), z);
    if (v.material.w > 3.5 && v.material.w < 3.8) {
        p.clip = float4(v.position.xy, (z - 0.125) * (80.0 / 79.875), z);
    }
    p.uv = v.uv;
    p.material = v.material;
    p.linearOutput = projection.z;
    p.normal = v.normal;
    p.viewPosition = v.position;
    p.grading = grade;
    return p;
}
Texture2DArray<float4> atlas : register(t0, space2);
SamplerState surfaceSampler : register(s0, space2);
Texture2DArray<float4> enemyAtlas : register(t1, space2);
SamplerState enemySampler : register(s1, space2);
float4 PSMain(Varying p) : SV_Target0 {
    float3 rgb;
    float alpha = 1.0;
    if (p.material.w < 0.5) {
        rgb = saturate(atlas.Sample(surfaceSampler, float3(p.uv, 0)).rgb * p.material.x + p.material.y + p.material.z * float3(.21,.12,.045));
    } else if (p.material.w > 3.7 && p.material.w < 3.8) {
        float coverage = saturate((1.0 - dot(p.uv, p.uv)) * 2.0) * p.normal.x;
        uint2 pixel = uint2(p.clip.xy);
        float mask = float((pixel.x % 4u) + 4u * (pixel.y % 4u)) / 16.0;
        clip(coverage - mask - 0.01);
        rgb = p.material.rgb;
    } else if (abs(p.material.w - 3.625) < 0.007) {
        float4 base = enemyAtlas.Sample(enemySampler, float3(p.uv, 0));
        float4 detail = enemyAtlas.Sample(enemySampler, float3(p.uv, 1));
        float3 position = p.normal;
        float3 dx = ddx(position), dy = ddy(position);
        float3 face = cross(dx, dy);
        face *= rsqrt(max(dot(face,face), 1e-20));
        if (dot(face,position) > 0.0) face = -face;
        float2 ux = ddx(p.uv), uy = ddy(p.uv);
        float handed = ux.x * uy.y - ux.y * uy.x;
        float signUV = handed < 0.0 ? -1.0 : 1.0;
        float3 tangent = (dx * uy.y - dy * ux.y) * signUV;
        float3 bitangent = (dy * ux.x - dx * uy.x) * signUV;
        tangent *= rsqrt(max(dot(tangent,tangent),1e-16));
        bitangent *= rsqrt(max(dot(bitangent,bitangent),1e-16));
        float3 map = detail.rgb * 2.0 - 1.0;
        float3 normal = normalize(face * max(0.2,map.z) +
                                  (tangent * map.x + bitangent * map.y) * 0.7);
        float3 light = normalize(float3(-0.38,0.80,-0.42));
        float diffuse = saturate(dot(normal,light));
        float highlight = pow(saturate(dot(normal,normalize(light - normalize(position)))),
                              lerp(48.0,5.0,base.a));
        float3 albedo = lerp(base.rgb / 12.92, pow((base.rgb + 0.055) / 1.055, 2.4), step(0.04045,base.rgb));
        float falloff = rcp(1.0 + max(0.0,position.z) * 0.10);
        float nearLight = saturate(1.0 - length((position - float3(0,0,0.85))
                                  * float3(1.6,0.95,0.57)) / 1.9);
        float3 shaded = saturate((albedo * (0.44 + 0.49*diffuse) +
                                  highlight * lerp(0.02, albedo * 0.30 + 0.03, detail.a))
                                 * falloff * p.material.x +
                                 p.material.y * nearLight * nearLight * float3(.13,.064,.026));
        rgb = lerp(shaded*12.92,1.055*pow(shaded,1.0/2.4)-0.055,step(0.0031308,shaded));
    } else if (p.material.w > 3.5 && p.material.w < 3.7) {
        rgb = p.material.rgb;
    } else if (p.material.w < 4.5) {
        // An uneven plume with a compact core and stepped amber edges.
        // Discard the empty parts of the quad before they can write depth.
        float2 uv = floor(p.uv * 19.0 + 0.5) / 19.0;
        float seed = p.material.y;
        float2 bend = float2(uv.x + 0.23 * uv.y * uv.y - 0.12, uv.y);
        float body = 1.0 - length(bend * float2(1.46, 1.08));
        float curl = 0.74 - length((uv - float2(-0.33, -0.39)) * float2(1.85, 1.42));
        float ripple = 0.08 * sin(uv.y * 15.0 + uv.x * 8.0 + seed);
        float density = max(body, curl) + ripple;
        clip(density - 0.11);
        float energy = saturate(density * (0.63 + 0.37 * p.material.x));
        rgb = energy > 0.61 ? float3(1.0, 0.88, 0.56)
            : energy > 0.33 ? float3(1.0, 0.60, 0.19)
            : float3(0.80, 0.31, 0.08);
    } else if (p.material.w > 4.52 && p.material.w < 4.6) {
        rgb = p.material.rgb;
        alpha = p.uv.x;
    } else if (p.material.w > 4.6 && p.material.w < 4.75) {
        float2 uv = floor(p.uv * 14.0 + 0.5) / 14.0;
        float density = 0.8 - length(uv * float2(1.05, 1.25));
        density += 0.19 * sin(uv.x * 16 + uv.y * 14) * sin(uv.y * 21);
        uint2 pixel = uint2(p.clip.xy);
        float mask = float((pixel.x % 4u) + 4u * (pixel.y % 4u)) / 16.0;
        clip(saturate(density * 2) * p.normal.x - mask - 0.01);
        rgb = p.material.rgb;
    } else if (p.material.w < 4.75) {
        uint2 pixel = uint2(p.clip.xy);
        float threshold = float((pixel.x % 2u) + 2u * (pixel.y % 2u)) * 0.25;
        clip(p.uv.x - threshold - 0.01);
        rgb = p.material.rgb;
    } else if (p.material.w > 8.5) {
        float3 n = normalize(p.normal);
        float lighting = 0.57 + 0.43 * saturate(dot(n, normalize(float3(-0.45,-0.8,-0.40))));
        rgb = saturate(p.material.rgb * lighting + p.uv.x * float3(.24,.135,.052)
                       + p.uv.y * float3(.015,.065,.066));
    } else {
        float layer = 1.0 + 2.0 * (round(p.material.w) - 5.0);
        float4 base = atlas.Sample(surfaceSampler, float3(p.uv, layer));
        float4 surface = atlas.Sample(surfaceSampler, float3(p.uv, layer + 1.0));
        float3 normal = normalize(p.normal);
        float3 dp1 = ddx(p.viewPosition), dp2 = ddy(p.viewPosition);
        float2 dt1 = ddx(p.uv), dt2 = ddy(p.uv);
        float3 tangent = cross(dp2,normal)*dt1.x + cross(normal,dp1)*dt2.x;
        float3 bitangent = cross(dp2,normal)*dt1.y + cross(normal,dp1)*dt2.y;
        float basis = rsqrt(max(max(dot(tangent,tangent),dot(bitangent,bitangent)),1e-16));
        float2 perturbed = (surface.xy * 2.0 - 1.0) * float2(1.0, -1.0);
        normal = normalize(normal * max(surface.z * 2.0 - 1.0,0.2)
                           + (tangent*perturbed.x + bitangent*perturbed.y)*basis);
        float3 light = normalize(float3(-0.45,-0.8,-0.40));
        float diffuse = saturate(dot(normal,light));
        float specular = pow(saturate(dot(normal,normalize(light - normalize(p.viewPosition)))),
                             lerp(40.0,5.0,base.a));
        rgb = saturate(base.rgb * (0.69 + 0.26 * diffuse + 0.13 * p.material.x)
                       + specular * (0.06 + surface.a * 0.15)
                       + p.material.y * float3(0.015,0.065,0.066)
                       + p.material.z * float3(.32,.18,.065));
    }
    if (p.material.w < 4.49 || p.material.w >= 4.75) {
        rgb = lerp(rgb, dot(rgb,float3(0.2126,0.7152,0.0722)).xxx, p.grading.x);
        rgb = saturate(rgb * (1.0 - 0.22*p.grading.y)
             + float3(0.24,0.012,0.018)*p.grading.y + lerp(float3(0.075,0.035,0.13), p.grading.w >= 0.0 ? float3(0.12,0.085,0.025) : float3(0.017,0.05,0.095), abs(p.grading.w))*p.grading.z);
    }
    float3 decoded = lerp(rgb / 12.92, pow((rgb + 0.055) / 1.055, 2.4), step(0.04045, rgb));
    return float4(lerp(rgb, decoded, p.linearOutput),alpha);
}
