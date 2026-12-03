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

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

struct FragOut {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

@group(0) @binding(0) var<uniform> frame: FrameUniform;

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VertexOut {
    var coords = array<vec2<f32>, 4>(
        vec2<f32>(-1.0,  1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>( 1.0, -1.0),
    );
    var out: VertexOut;
    out.pos = vec4<f32>(coords[idx], 0.0, 1.0);
    out.ndc = coords[idx];
    return out;
}

fn unproject(ndc: vec3<f32>) -> vec3<f32> {
    let world = frame.inv_view_proj * vec4<f32>(ndc, 1.0);
    return world.xyz / world.w;
}

fn grid_layer(xz: vec2<f32>, scale: f32) -> f32 {
    let coord = xz / scale;
    let deriv = fwidth(coord);
    let grid = abs(fract(coord - 0.5) - 0.5) / max(deriv, vec2<f32>(1e-5));
    let line_x = (1.0 - min(grid.x, 1.0)) * (1.0 - smoothstep(0.5, 1.5, deriv.x));
    let line_y = (1.0 - min(grid.y, 1.0)) * (1.0 - smoothstep(0.5, 1.5, deriv.y));
    return max(line_x, line_y);
}

@fragment
fn fs_main(in: VertexOut) -> FragOut {
    let near_pt = unproject(vec3<f32>(in.ndc, 0.0));
    let far_pt = unproject(vec3<f32>(in.ndc, 0.999));
    let ray_dir = normalize(far_pt - near_pt);

    if (ray_dir.y >= -0.002) {
        discard;
    }

    let t = -near_pt.y / ray_dir.y;
    let world_pos = near_pt + t * ray_dir;
    let xz = world_pos.xz;
    let dist = length(xz - frame.camera_pos.xz);

    let minor = grid_layer(xz, 1.0) * 0.25;
    let major = grid_layer(xz, 10.0) * 0.55;
    var alpha = max(minor, major);
    var color = vec3<f32>(0.55, 0.58, 0.62);

    let deriv = clamp(fwidth(xz), vec2<f32>(1e-5), vec2<f32>(0.15));
    let axis_z = (1.0 - min(abs(xz.x) / deriv.x, 1.0)) * (1.0 - smoothstep(0.5, 2.0, fwidth(xz.x)));
    let axis_x = (1.0 - min(abs(xz.y) / deriv.y, 1.0)) * (1.0 - smoothstep(0.5, 2.0, fwidth(xz.y)));

    if (axis_z > 0.01) {
        color = mix(color, vec3<f32>(0.25, 0.55, 1.0), axis_z);
        alpha = max(alpha, axis_z * 0.9);
    }
    if (axis_x > 0.01) {
        color = mix(color, vec3<f32>(1.0, 0.3, 0.3), axis_x);
        alpha = max(alpha, axis_x * 0.9);
    }

    let dist_fade = 1.0 - smoothstep(40.0, 220.0, dist);
    let angle_fade = smoothstep(0.005, 0.08, abs(ray_dir.y));
    alpha *= dist_fade * angle_fade;

    if (alpha < 0.01) {
        discard;
    }

    let clip_pos = frame.view_proj * vec4<f32>(world_pos, 1.0);
    var out: FragOut;
    out.color = vec4<f32>(color, alpha);
    out.depth = clip_pos.z / clip_pos.w;
    return out;
}
