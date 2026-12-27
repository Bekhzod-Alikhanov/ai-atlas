struct Frame {
  view: mat4x4<f32>,
  sun: mat4x4<f32>,
  // Position of the camera
  eye: vec4<f32>,
  // Direction to the sun; w: strength of shadows on the ground
  sun_dir: vec4<f32>,
  // melt, sheet height
  shape: vec4<f32>,
  // melt origin x and z, spread, reach
  melt: vec4<f32>,
  // Colour of the ground, the paint of the wall; w: rank level of the ground
  ground: vec4<f32>,
};
@group(0) @binding(0) var<uniform> f: Frame;
@group(1) @binding(0) var shadow_map: texture_depth_2d;
@group(1) @binding(1) var shadow_cmp: sampler_comparison;

const WALL = 1u;
const RIM = 2u;
const EDGE_A = 4u;
const EDGE_B = 8u;
const INDEX_A = 16u;
const INDEX_B = 32u;
const FOOT_A = 64u;
const FOOT_B = 128u;
const FLOOR = 256u;
const BASE = 197.0;

struct Top {
  @builtin(position) clip: vec4<f32>,
  @location(0) world: vec3<f32>,
  @location(1) dist: f32,
  @location(2) mixed: f32,
  @location(3) @interpolate(flat, either) flags: u32,
};

fn melt_at(p: vec2<f32>) -> f32 {
  let d = min(distance(p, f.melt.xy) / f.melt.w, 1.0);
  let x = clamp(f.shape.x * (1.0 + f.melt.z) - d * f.melt.z, 0.0, 1.0);
  return x * x * (3.0 - 2.0 * x);
}

fn place(pos: vec2<f32>, rank: vec2<f32>, flags: u32) -> vec4<f32> {
  let m = melt_at(pos);
  var r = mix(rank.x, rank.y, m);
  var y = max((f.ground.w - r) * f.shape.y, 0.0);
  if ((flags & FLOOR) != 0u) { y = 0.0; }
  return vec4<f32>(pos.x, y, pos.y, m);
}

@vertex
fn vs(@location(0) pos: vec2<f32>, @location(1) rank: vec2<f32>, @location(2) dist: f32, @location(3) flags: u32) -> Top {
  let p = place(pos, rank, flags);
  var o: Top;
  o.world = p.xyz;
  o.clip = f.view * vec4<f32>(p.xyz, 1.0);
  o.dist = dist;
  o.mixed = p.w;
  o.flags = flags;
  return o;
}

@vertex
fn vs_shadow(@location(0) pos: vec2<f32>, @location(1) rank: vec2<f32>, @location(2) dist: f32, @location(3) flags: u32) -> @builtin(position) vec4<f32> {
  return f.sun * vec4<f32>(place(pos, rank, flags).xyz, 1.0);
}

// Plaster: white at rank 1, greyer with every sheet down. The same numbers as in `plan.rs`.
fn ramp(rank: f32) -> vec3<f32> {
  let c0 = vec3<f32>(1.050, 1.040, 1.010);
  let c1 = vec3<f32>(0.700, 0.685, 0.650);
  let c2 = vec3<f32>(0.355, 0.345, 0.325);
  let c3 = vec3<f32>(0.145, 0.140, 0.132);
  let c4 = vec3<f32>(0.048, 0.046, 0.043);
  if (rank < 20.0) { return mix(c0, c1, clamp((rank - 1.0) / 19.0, 0.0, 1.0)); }
  if (rank < 60.0) { return mix(c1, c2, (rank - 20.0) / 40.0); }
  if (rank < 120.0) { return mix(c2, c3, (rank - 60.0) / 60.0); }
  return mix(c3, c4, clamp((rank - 120.0) / 76.0, 0.0, 1.0));
}

fn lit(world: vec3<f32>, n: vec3<f32>) -> f32 {
  let s = f.sun * vec4<f32>(world + n * 0.006, 1.0);
  let uv = vec2<f32>(s.x * 0.5 + 0.5, 0.5 - s.y * 0.5);
  let texel = 1.0 / 2048.0;
  var sum = 0.0;
  for (var i = -2; i <= 2; i++) {
    for (var j = -2; j <= 2; j++) {
      let o = vec2<f32>(f32(i), f32(j)) * texel * 1.3;
      sum += textureSampleCompareLevel(shadow_map, shadow_cmp, uv + o, s.z - 0.0008);
    }
  }
  let inside = step(0.0, uv.x) * step(uv.x, 1.0) * step(0.0, uv.y) * step(uv.y, 1.0);
  return mix(1.0, sum / 25.0, inside);
}

fn encode(c: vec3<f32>) -> vec4<f32> {
  let x = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
  let hi = 1.055 * pow(x, vec3<f32>(1.0 / 2.4)) - 0.055;
  return vec4<f32>(select(hi, x * 12.92, x <= vec3<f32>(0.0031308)), 1.0);
}

fn has(flags: u32, bit: u32) -> f32 { return select(0.0, 1.0, (flags & bit) != 0u); }

@fragment
fn fs(v: Top) -> @location(0) vec4<f32> {
  // Derivatives need uniform control flow, so they stand before any branch.
  let sun = f.sun_dir.xyz;
  let dx = dpdx(v.world);
  let dy = dpdy(v.world);
  let aa = max(fwidth(v.dist), 1e-6);
  let level = f.ground.w - v.world.y / f.shape.y;
  let la = max(fwidth(level), 1e-5);

  if ((v.flags & FLOOR) != 0u) {
    let shade = lit(v.world, vec3<f32>(0.0, 1.0, 0.0));
    let far = smoothstep(1.6, 5.0, length(v.world.xz));
    return encode(f.ground.rgb * mix(mix(1.0 - 0.45 * f.sun_dir.w, 1.0, shade), 1.0, far));
  }

  if ((v.flags & WALL) != 0u) {
    var n = cross(dx, dy);
    n = n / max(length(n), 1e-12);
    if (dot(n, f.eye.xyz - v.world) < 0.0) { n = -n; }
    let sheet = floor(level + 0.0005);
    var c = ramp(sheet) * 0.86;
    // Every tenth sheet is dark, so a drop can be counted.
    let tenth = 1.0 - step(0.5, sheet - floor(sheet / 10.0) * 10.0);
    c = mix(c, c * 0.34, tenth * smoothstep(2.4, 0.9, la));
    // Joint between sheets, dropped where it would alias.
    let joint = abs(fract(level + 0.5) - 0.5) / la;
    c = c * (1.0 - 0.38 * (1.0 - smoothstep(0.3, 1.2, joint)) * smoothstep(0.40, 0.16, la));
    let direct = max(dot(n, sun), 0.0) * lit(v.world, n);
    return encode(c * (0.44 + 0.10 * n.z + 0.85 * direct));
  }

  // Flat terrace.
  var c = ramp(level);
  let m = v.mixed;
  let px = v.dist / aa;
  let line = has(v.flags, EDGE_A) * (1.0 - m) + has(v.flags, EDGE_B) * m;
  let tenth = has(v.flags, INDEX_A) * (1.0 - m) + has(v.flags, INDEX_B) * m;
  let foot = has(v.flags, FOOT_A) * (1.0 - m) + has(v.flags, FOOT_B) * m;
  // Shading helps to see steps from the side. From above it would only hide the lines.
  let depth = 0.3 + 0.7 * f.sun_dir.w;
  c = c * (1.0 - 0.42 * depth * foot * exp(-v.dist / 0.016));
  c = mix(c, c * 0.45, clamp(line, 0.0, 1.0) * 0.34 * (1.0 - smoothstep(0.2, 1.0, px)));
  c = mix(c, vec3<f32>(0.007), clamp(tenth, 0.0, 1.0) * 0.9 * (1.0 - smoothstep(0.8, 1.7, px)));
  let direct = sun.y * mix(1.0, lit(v.world, vec3<f32>(0.0, 1.0, 0.0)), depth);
  return encode(c * (0.34 + 0.80 * direct));
}

// Markers, route and the measuring rod.
struct Prop {
  @builtin(position) clip: vec4<f32>,
  @location(0) world: vec3<f32>,
  @location(1) normal: vec3<f32>,
  @location(2) color: vec4<f32>,
};

@vertex
fn vs_prop(@location(0) pos: vec3<f32>, @location(1) normal: vec3<f32>, @location(2) color: vec4<f32>) -> Prop {
  var o: Prop;
  o.world = pos;
  o.clip = f.view * vec4<f32>(pos, 1.0);
  o.normal = normal;
  o.color = color;
  return o;
}

@vertex
fn vs_prop_shadow(@location(0) pos: vec3<f32>, @location(1) normal: vec3<f32>, @location(2) color: vec4<f32>) -> @builtin(position) vec4<f32> {
  return f.sun * vec4<f32>(pos, 1.0);
}

@fragment
fn fs_prop(v: Prop) -> @location(0) vec4<f32> {
  let n = normalize(v.normal);
  let shade = 0.45 + 0.75 * max(dot(n, f.sun_dir.xyz), 0.0) * lit(v.world, n);
  return encode(v.color.rgb * mix(1.0, shade, v.color.a));
}

@fragment
fn fs_hidden(v: Prop) -> @location(0) vec4<f32> {
  return vec4<f32>(encode(v.color.rgb).rgb, 0.42);
}
