struct FrameUniform {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    camera_pos: vec3<f32>,
    time: f32,
    sun_dir: vec3<f32>,
    sun_intensity: f32,
    sun_color: vec3<f32>,
    _pad: f32,
};

@group(0) @binding(0)
var<uniform> frame: FrameUniform;

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VertexOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0),
    );
    let p = positions[idx];

    var out: VertexOut;
    out.clip_pos = vec4<f32>(p, 1.0, 1.0);
    out.ndc = p;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let far_clip = vec4<f32>(in.ndc, 1.0, 1.0);
    let world_h = frame.inv_view_proj * far_clip;
    let world_pos = world_h.xyz / world_h.w;
    let dir = normalize(world_pos - frame.camera_pos);

    let sun_dir = normalize(frame.sun_dir);
    let sun_height = clamp(sun_dir.y * 0.5 + 0.5, 0.0, 1.0);

    let zenith_day = vec3<f32>(0.16, 0.38, 0.78);
    let horizon_day = vec3<f32>(0.65, 0.80, 0.95);
    let zenith_sunset = vec3<f32>(0.08, 0.12, 0.28);
    let horizon_sunset = vec3<f32>(0.95, 0.45, 0.22);

    let day_factor = smoothstep(0.35, 0.65, sun_height);
    let zenith_col = mix(zenith_sunset, zenith_day, day_factor);
    let horizon_col = mix(horizon_sunset, horizon_day, day_factor);

    let up = clamp(dir.y, 0.0, 1.0);
    let horizon_t = pow(1.0 - up, 3.5);
    var sky = mix(zenith_col, horizon_col, horizon_t);

    if dir.y < 0.0 {
        let ground_col = horizon_col * 0.35;
        sky = mix(horizon_col, ground_col, clamp(-dir.y * 4.0, 0.0, 1.0));
    }

    let sun_dot = max(dot(dir, sun_dir), 0.0);
    let mie_halo = pow(sun_dot, 12.0) * 0.35 + pow(sun_dot, 96.0) * 0.8;
    let sun_disc = smoothstep(0.9985, 0.9995, sun_dot) * 6.0;
    sky += frame.sun_color * frame.sun_intensity * (mie_halo + sun_disc);

    return vec4<f32>(sky, 1.0);
}