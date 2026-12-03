struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOut {
    var out: VertexOut;
    let world_pos = obj.model * vec4<f32>(in.position, 1.0);
    out.clip_pos = frame.view_proj * world_pos;
    out.world_position = world_pos.xyz;
    out.world_normal = normalize((obj.normal_matrix * vec4<f32>(in.normal, 0.0)).xyz);
    out.uv = in.position.xz + vec2<f32>(0.5, 0.5);
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let n = normalize(in.world_normal);
    let l = normalize(frame.sun_dir);
    let uv = in.world_position.xz * props.uv_scale;

    let grass = sample_tex(TEX_GRASS, uv);
    let rock  = sample_tex(TEX_ROCK, uv);
    let snow  = sample_tex(TEX_SNOW, uv);

    // Сползание на крутых склонах (n.y = 1.0 на плоскости, 0.0 на отвесной стене)
    let slope = 1.0 - clamp(n.y, 0.0, 1.0);
    var albedo = mix(grass, rock, smoothstep(0.2, 0.45, slope));

    // Снег держится только выше snow_height и на пологих участках (n.y > snow_slope)
    let height_mask = smoothstep(props.snow_height - 1.5, props.snow_height + 1.5, in.world_position.y);
    let flat_mask = smoothstep(props.snow_slope - 0.1, props.snow_slope + 0.1, n.y);
    albedo = mix(albedo, snow, height_mask * flat_mask);

    let ndotl = max(dot(n, l), 0.0);
    let ambient = vec3<f32>(0.16, 0.19, 0.25);
    let lit = albedo * (ambient + frame.sun_color * frame.sun_intensity * ndotl);

    return vec4<f32>(lit, 1.0);
}