// Rectangle, radii and crop origin are raster pixels. The crop includes a
// kernel halo, so an edge inside the menu sees the same source as its neighbor.
struct Instance {
    @location(0) rect: vec4f,
    @location(1) radii: vec4f,
    @location(2) crop_extent: vec4f,
    @location(3) tint: vec4f,
}
struct Varying {
    @builtin(position) position: vec4f,
    @location(0) @interpolate(flat) rect: vec4f,
    @location(1) @interpolate(flat) radii: vec4f,
    @location(2) @interpolate(flat) origin: vec2f,
    @location(3) @interpolate(flat) tint: vec4f,
}
@group(0) @binding(0) var working: texture_multisampled_2d<f32>;
@group(0) @binding(1) var crop: texture_2d<f32>;

@vertex fn vs_crop(input: Instance, @builtin(vertex_index) vertex: u32) -> Varying {
    let positions = array<vec2f,3>(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3));
    return Varying(vec4f(positions[vertex],0,1), input.rect, input.radii, input.crop_extent.xy, input.tint);
}
@fragment fn fs_crop(v: Varying) -> @location(0) vec4f {
    let pixel = vec2i(v.position.xy + v.origin);
    let count = textureNumSamples(working);
    var color = vec4f(0);
    for (var i = 0u; i < count; i++) {
        color += textureLoad(working, pixel, i32(i));
    }
    return color / f32(count);
}

@vertex fn vs_card(input: Instance, @builtin(vertex_index) vertex: u32) -> Varying {
    let corners = array<vec2f,6>(vec2f(0,0),vec2f(1,0),vec2f(0,1),vec2f(0,1),vec2f(1,0),vec2f(1,1));
    let p = (input.rect.xy + corners[vertex] * input.rect.zw) / input.crop_extent.zw;
    return Varying(vec4f(p * vec2f(2,-2) + vec2f(-1,1),0,1), input.rect, input.radii, input.crop_extent.xy, input.tint);
}
@fragment fn fs_card(v: Varying) -> @location(0) vec4f {
    let half_size = v.rect.zw * 0.5;
    let corner = min(v.radii.zw, half_size);
    let distance = abs(v.position.xy - (v.rect.xy + half_size)) - half_size + corner;
    if length(max(distance,vec2f(0)) / max(corner,vec2f(0.001))) > 1.0 { discard; }

    let p = vec2i(v.position.xy - v.origin);
    let limit = vec2i(textureDimensions(crop)) - vec2i(1);
    let weights = array<f32,5>(1,4,6,4,1);
    var filtered = vec3f(0);
    for (var y = 0; y < 5; y++) {
        for (var x = 0; x < 5; x++) {
            let delta = vec2i(round(vec2f(f32(x-2),f32(y-2)) * 0.5 * v.radii.xy));
            filtered += textureLoad(crop, clamp(p+delta,vec2i(0),limit),0).rgb * (weights[x]*weights[y]/256.0);
        }
    }
    let tint = select(pow((v.tint.rgb + 0.055)/1.055, vec3f(2.4)), v.tint.rgb/12.92, v.tint.rgb <= vec3f(0.04045));
    return vec4f(mix(filtered,tint,v.tint.a),1);
}
