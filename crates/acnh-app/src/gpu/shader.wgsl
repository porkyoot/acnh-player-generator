struct Uniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    // x = alpha_cutoff (> 0 for MASK), y = is_unlit_grid (1.0 for grid), z = wireframe_tint
    params: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> u_scene: Uniforms;

@group(1) @binding(0)
var t_albedo: texture_2d<f32>;
@group(1) @binding(1)
var s_albedo: sampler;
@group(1) @binding(2)
var t_orm: texture_2d<f32>;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_nrm: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_pos = u_scene.view_proj * vec4<f32>(in.position, 1.0);
    out.world_pos = in.position;
    out.world_nrm = normalize(in.normal);
    out.uv = in.uv;
    out.color = in.color;
    return out;
}

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    return pow(max(c, vec3<f32>(0.0)), vec3<f32>(2.2));
}

fn linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    return pow(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(1.0 / 2.2));
}

@fragment
fn fs_main(in: VertexOutput, @builtin(front_facing) is_front: bool) -> @location(0) vec4<f32> {
    if u_scene.params.y > 0.5 {
        return in.color;
    }

    let tex = textureSample(t_albedo, s_albedo, in.uv);
    let alpha = tex.a;
    if u_scene.params.x > 0.0 && alpha < u_scene.params.x {
        discard;
    }

    let orm = textureSample(t_orm, s_albedo, in.uv);
    let ao = mix(1.0, orm.r, 0.75);
    let roughness = clamp(orm.g, 0.18, 0.96);

    let base_lin = srgb_to_linear(tex.rgb);
    let raw_n = normalize(in.world_nrm);
    let n = select(-raw_n, raw_n, is_front);
    let v = normalize(u_scene.camera_pos.xyz - in.world_pos);

    // Cozy 3-point island studio lighting
    let key_dir = normalize(vec3<f32>(0.45, 0.72, 0.53));
    let fill_dir = normalize(vec3<f32>(-0.62, 0.35, 0.40));
    let half_vec = normalize(key_dir + v);

    // Softened wrap diffuse so character faces stay warm and readable
    let ndl_key = clamp((dot(n, key_dir) + 0.30) / 1.30, 0.0, 1.0);
    let ndl_fill = clamp((dot(n, fill_dir) + 0.45) / 1.45, 0.0, 1.0);
    let sky_hemi = mix(vec3<f32>(0.80, 0.76, 0.74), vec3<f32>(1.00, 0.98, 0.95), n.y * 0.5 + 0.5);

    let spec_pow = mix(48.0, 6.0, roughness);
    let spec_strength = mix(0.26, 0.03, roughness);
    let spec = pow(max(dot(n, half_vec), 0.0), spec_pow) * spec_strength;

    let rim = pow(1.0 - max(dot(n, v), 0.0), 3.2) * 0.10;

    let diffuse_light = sky_hemi * 0.44 + vec3<f32>(1.00, 0.97, 0.92) * (ndl_key * 0.66) + vec3<f32>(0.78, 0.86, 0.96) * (ndl_fill * 0.22);
    let lit_linear = (base_lin * diffuse_light * ao) + vec3<f32>(spec + rim);

    return vec4<f32>(linear_to_srgb(lit_linear), alpha);
}
