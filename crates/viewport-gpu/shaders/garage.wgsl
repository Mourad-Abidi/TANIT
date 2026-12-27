struct GarageGlobals {
    vp: mat4x4<f32>,     // depth-reversed view-projection matrix (CAD world mm -> clip)
    model: mat4x4<f32>,  // garage-local mm -> CAD world mm (solid stays still!)
    eye: vec4<f32>,      // xyz = camera eye in CAD world mm, w = transition opacity (0..1)
    params: vec4<f32>,   // x = ambient strength, y = light intensity, z = linear_output, w = quality (0=Low,1=Med,2=High,3=Ultra)
};

struct GarageMaterial {
    base_color: vec4<f32>,   // linear RGBA
    emissive: vec4<f32>,     // linear RGB, w = alpha_blend (1.0 if transparent)
    pbr: vec4<f32>,          // x = metallic, y = roughness, z = has_texture (1.0/0.0), w = unused
};

@group(0) @binding(0) var<uniform> g: GarageGlobals;
@group(1) @binding(0) var<uniform> m: GarageMaterial;
@group(1) @binding(1) var base_tex: texture_2d<f32>;
@group(1) @binding(2) var base_smp: sampler;

struct VertIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_n: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

@vertex
fn vs_garage(v: VertIn) -> VertOut {
    var o: VertOut;
    let wp = g.model * vec4<f32>(v.pos, 1.0);
    // `g.vp` is already depth-reversed on the CPU in f64 (`gpu_view_proj_turned`),
    // matching the CAD viewport's exact depth precision with no f32 cancellation.
    o.clip_pos = g.vp * wp;
    o.world_pos = wp.xyz;
    o.world_n = (g.model * vec4<f32>(v.normal, 0.0)).xyz;
    o.uv = v.uv;
    return o;
}

fn garage_srgb_encode(c: vec3<f32>) -> vec3<f32> {
    let clamped = max(c, vec3<f32>(0.0));
    return select(
        clamped * 12.92,
        1.055 * pow(clamped, vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055),
        clamped > vec3<f32>(0.0031308)
    );
}

fn garage_srgb_decode(c: vec3<f32>) -> vec3<f32> {
    let clamped = max(c, vec3<f32>(0.0));
    return select(
        clamped / 12.92,
        pow((clamped + vec3<f32>(0.055)) / 1.055, vec3<f32>(2.4)),
        clamped > vec3<f32>(0.04045)
    );
}

fn safe_unit(v: vec3<f32>) -> vec3<f32> {
    let l = length(v);
    if (l < 1e-6) {
        return vec3<f32>(0.0, 0.0, 1.0);
    }
    return v / l;
}

fn point_light_contrib(
    wp: vec3<f32>,
    n: vec3<f32>,
    v: vec3<f32>,
    albedo: vec3<f32>,
    metallic: f32,
    roughness: f32,
    lpos: vec3<f32>,
    lcol: vec3<f32>,
    radius: f32,
    with_spec: bool,
) -> vec3<f32> {
    let to_l = lpos - wp;
    let d2 = dot(to_l, to_l);
    let dist = sqrt(max(d2, 1.0));
    let l = to_l / dist;
    let ndl = max(dot(n, l), 0.0);
    if (ndl <= 0.0) {
        return vec3<f32>(0.0);
    }
    let atten = 1.0 / (1.0 + (dist / radius) * (dist / radius));
    let diffuse = albedo * (1.0 - metallic) * (1.0 / 3.14159265);
    if (!with_spec) {
        return diffuse * lcol * ndl * atten;
    }
    let h = safe_unit(l + v);
    let ndh = max(dot(n, h), 0.0);
    let r = max(roughness, 0.08);
    let a = r * r;
    let a2 = a * a;
    let denom = (ndh * ndh) * (a2 - 1.0) + 1.0;
    let spec_d = a2 / max(3.14159265 * denom * denom, 1e-5);
    let f0 = mix(vec3<f32>(0.04), albedo, metallic);
    let f = f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - max(dot(h, v), 0.0), 5.0);
    let spec = f * min(spec_d * 0.25, 4.0);
    return (diffuse + spec) * lcol * ndl * atten;
}

@fragment
fn fs_garage(i: VertOut) -> @location(0) vec4<f32> {
    let fade = clamp(g.eye.w, 0.0, 1.0);
    var base = m.base_color.xyz;
    var alpha = m.base_color.w * fade;
    if (m.pbr.z > 0.5) {
        let s = textureSample(base_tex, base_smp, i.uv);
        base = base * garage_srgb_decode(s.xyz);
        alpha = alpha * s.w;
    }
    let n = safe_unit(i.world_n);
    let v = safe_unit(g.eye.xyz - i.world_pos);
    let metallic = clamp(m.pbr.x, 0.0, 1.0);
    let roughness = clamp(m.pbr.y, 0.06, 1.0);
    let quality = g.params.w; // 0 = Low, 1 = Medium, 2 = High, 3 = Ultra

    let intensity = g.params.y;
    let warm = vec3<f32>(1.0, 0.96, 0.90) * (1.85 * intensity);
    var lit = vec3<f32>(0.0);

    // Transform garage-local light positions into world space using `g.model`
    if (quality < 0.5) {
        // Low: single overhead diffuse key light (fastest)
        let l0 = (g.model * vec4<f32>(0.0, 800.0, 2650.0, 1.0)).xyz;
        lit += point_light_contrib(i.world_pos, n, v, base, metallic, roughness, l0, warm * 1.4, 5200.0, false);
    } else if (quality < 1.5) {
        // Medium: 2 ceiling lights with specular
        let l0 = (g.model * vec4<f32>(-1100.0, 500.0, 2650.0, 1.0)).xyz;
        let l1 = (g.model * vec4<f32>( 1100.0, 500.0, 2650.0, 1.0)).xyz;
        lit += point_light_contrib(i.world_pos, n, v, base, metallic, roughness, l0, warm * 1.2, 4600.0, true);
        lit += point_light_contrib(i.world_pos, n, v, base, metallic, roughness, l1, warm * 1.2, 4600.0, true);
    } else {
        // High & Ultra: all 4 ceiling lights + workbench task light
        let l0 = (g.model * vec4<f32>(-1200.0, -750.0, 2650.0, 1.0)).xyz;
        let l1 = (g.model * vec4<f32>( 1200.0, -750.0, 2650.0, 1.0)).xyz;
        let l2 = (g.model * vec4<f32>(-1200.0,  1750.0, 2650.0, 1.0)).xyz;
        let l3 = (g.model * vec4<f32>( 1200.0,  1750.0, 2650.0, 1.0)).xyz;
        let l4 = (g.model * vec4<f32>(0.0, 2550.0, 2220.0, 1.0)).xyz;
        lit += point_light_contrib(i.world_pos, n, v, base, metallic, roughness, l0, warm, 3800.0, true);
        lit += point_light_contrib(i.world_pos, n, v, base, metallic, roughness, l1, warm, 3800.0, true);
        lit += point_light_contrib(i.world_pos, n, v, base, metallic, roughness, l2, warm, 3800.0, true);
        lit += point_light_contrib(i.world_pos, n, v, base, metallic, roughness, l3, warm, 3800.0, true);
        lit += point_light_contrib(i.world_pos, n, v, base, metallic, roughness, l4, vec3<f32>(1.0, 0.98, 0.94) * (1.4 * intensity), 2400.0, true);
    }

    // Hemisphere ambient bounce (brighter ceiling bounce, subtle warm floor bounce)
    let hemi = 0.5 + 0.5 * n.z;
    let amb_scale = select(g.params.x, g.params.x * 1.12, quality >= 2.5);
    let amb_col = mix(vec3<f32>(0.28, 0.27, 0.26), vec3<f32>(0.55, 0.57, 0.60), hemi) * amb_scale;
    let f0 = mix(vec3<f32>(0.04), base, metallic);
    var ambient = base * (1.0 - metallic) * amb_col + f0 * amb_col * (0.65 * (1.0 - roughness * 0.6));

    // Ultra: subtle Fresnel rim lift on metals & edges
    if (quality >= 2.5) {
        let rim = pow(1.0 - max(dot(n, v), 0.0), 3.0) * 0.08 * (1.0 - roughness * 0.5);
        ambient += mix(vec3<f32>(0.85, 0.90, 0.96), base, metallic) * rim * g.params.x;
    }

    // Emissive lamps
    var col = lit + ambient + m.emissive.xyz * 1.4;
    // Soft Reinhard-like roll-off to keep highlights crisp
    col = col / (vec3<f32>(1.0) + col * 0.28);

    if (g.params.z > 0.5) {
        return vec4<f32>(col, alpha);
    }
    return vec4<f32>(garage_srgb_encode(col), alpha);
}
