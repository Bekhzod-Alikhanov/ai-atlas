struct Frame {
  view: mat4x4<f32>,
  sun: mat4x4<f32>,
  // Position of the camera; w: 1 paints the sheets a reform adds
  eye: vec4<f32>,
  // Direction to the sun; w: strength of shadows on the ground
  sun_dir: vec4<f32>,
  // melt, leader view, sheet height, leader count
  shape: vec4<f32>,
  // melt origin x and z, spread, reach
  melt: vec4<f32>,
  // Colour of the ground; w: rank level of the ground
  ground: vec4<f32>,
  // Score of a leader as a plane over the map: a * x + b * z + c
  plane: array<vec4<f32>, 6>,
  tint: array<vec4<f32>, 6>,
  // How visible the glass relief of the goal is; how far several reliefs have spread to their places
  glass: vec4<f32>,
  // Places of the reliefs on the ground
  seat: array<vec4<f32>, 6>,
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
  if (rank.x < BASE - 0.5) { r = mix(r, 1.0, f.shape.y); }
  var y = max((f.ground.w - r) * f.shape.z, 0.0);
  if ((flags & FLOOR) != 0u) { y = 0.0; }
  let at = pos + f.seat[(flags >> 9u) & 7u].xy * f.glass.y;
  return vec4<f32>(at.x, y, at.y, m);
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

// One family from deep petrol to chalk. Lightness only grows towards rank 1.
fn ramp(rank: f32) -> vec3<f32> {
  let c0 = vec3<f32>(0.940, 0.925, 0.760);
  let c1 = vec3<f32>(0.640, 0.760, 0.480);
  let c2 = vec3<f32>(0.235, 0.480, 0.340);
  let c3 = vec3<f32>(0.060, 0.210, 0.215);
  let c4 = vec3<f32>(0.018, 0.070, 0.090);
  if (rank < 20.0) { return mix(c0, c1, clamp((rank - 1.0) / 19.0, 0.0, 1.0)); }
  if (rank < 60.0) { return mix(c1, c2, (rank - 20.0) / 40.0); }
  if (rank < 120.0) { return mix(c2, c3, (rank - 60.0) / 60.0); }
  return mix(c3, c4, clamp((rank - 120.0) / 76.0, 0.0, 1.0));
}

// Sheets that a reform adds. Lighter towards rank 1, like the published ones, so the shape stays visible.
fn added_ramp(rank: f32) -> vec3<f32> {
  let c0 = vec3<f32>(1.003, 0.392, 0.254);
  let c1 = vec3<f32>(0.940, 0.279, 0.146);
  let c2 = vec3<f32>(0.762, 0.143, 0.055);
  let c3 = vec3<f32>(0.533, 0.073, 0.025);
  let c4 = vec3<f32>(0.302, 0.039, 0.016);
  if (rank < 20.0) { return mix(c0, c1, clamp((rank - 1.0) / 19.0, 0.0, 1.0)); }
  if (rank < 60.0) { return mix(c1, c2, (rank - 20.0) / 40.0); }
  if (rank < 120.0) { return mix(c2, c3, (rank - 60.0) / 60.0); }
  return mix(c3, c4, clamp((rank - 120.0) / 76.0, 0.0, 1.0));
}

// 1 when the sheet at this level was not there before.
fn fresh(level: f32, flags: u32) -> f32 {
  return f.eye.w * step(level, f32(flags >> 16u) - 0.5);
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
  let sun = f.sun_dir.xyz;
  let dx = dpdx(v.world);
  let dy = dpdy(v.world);
  let aa = max(fwidth(v.dist), 1e-6);
  let level = f.ground.w - v.world.y / f.shape.z;
  let la = max(fwidth(level), 1e-5);

  // Who is first at this point. Exact: the leading planes are compared in every pixel.
  // It stands before any branch, because derivatives need uniform control flow.
  var best = -1e9;
  var second = -1e9;
  var tint = vec3<f32>(0.0);
  for (var i = 0; i < i32(f.shape.w); i++) {
    let p = f.plane[i];
    let s = p.x * v.world.x + p.y * v.world.z + p.z;
    if (s > best) {
      second = best;
      best = s;
      tint = f.tint[i].rgb;
    } else if (s > second) {
      second = s;
    }
  }
  let lead = best - second;
  let gap = lead / max(fwidth(lead), 1e-6);
  let ha = fwidth((v.world.x + v.world.z) * 22.0) * 2.0;

  if ((v.flags & FLOOR) != 0u) {
    let shade = lit(v.world, vec3<f32>(0.0, 1.0, 0.0));
    let far = smoothstep(1.6, 5.0, length(v.world.xz));
    return encode(f.ground.rgb * mix(mix(1.0 - 0.38 * f.sun_dir.w, 1.0, shade), 1.0, far));
  }

  if ((v.flags & WALL) != 0u) {
    var n = cross(dx, dy);
    n = n / max(length(n), 1e-12);
    if (dot(n, f.eye.xyz - v.world) < 0.0) { n = -n; }
    let sheet = floor(level + 0.0005);
    var c = mix(ramp(sheet), added_ramp(sheet), fresh(sheet, v.flags)) * 0.86;
    // Every tenth sheet is dark, so a drop can be counted.
    let tenth = 1.0 - step(0.5, sheet - floor(sheet / 10.0) * 10.0);
    c = mix(c, c * 0.34, tenth * smoothstep(2.4, 0.9, la));
    // Joint between sheets, dropped where it would alias.
    let joint = abs(fract(level + 0.5) - 0.5) / la;
    c = c * (1.0 - 0.38 * (1.0 - smoothstep(0.3, 1.2, joint)) * smoothstep(0.40, 0.16, la));
    let direct = max(dot(n, sun), 0.0) * lit(v.world, n);
    return encode(c * (0.40 + 0.10 * n.z + 0.85 * direct));
  }

  // Flat terrace. New ground is hatched as well, so colour is not the only sign.
  let added = fresh(level, v.flags);
  let hatch = abs(fract((v.world.x + v.world.z) * 22.0) - 0.5) * 2.0;
  let stripe = (1.0 - smoothstep(0.16 - ha, 0.16 + ha, hatch)) * smoothstep(0.9, 0.3, ha);
  var c = mix(ramp(level), added_ramp(level) * (1.0 - 0.22 * stripe), added);
  let m = v.mixed;
  let px = v.dist / aa;
  let line = has(v.flags, EDGE_A) * (1.0 - m) + has(v.flags, EDGE_B) * m;
  let tenth = has(v.flags, INDEX_A) * (1.0 - m) + has(v.flags, INDEX_B) * m;
  let foot = has(v.flags, FOOT_A) * (1.0 - m) + has(v.flags, FOOT_B) * m;
  let keep = 1.0 - f.shape.y;
  // Shading helps to see steps from the side. From above it would only hide the lines.
  let depth = 0.3 + 0.7 * f.sun_dir.w;
  c = c * (1.0 - 0.42 * depth * foot * keep * exp(-v.dist / 0.016));
  c = mix(c, c * 0.45, clamp(line, 0.0, 1.0) * keep * 0.34 * (1.0 - smoothstep(0.2, 1.0, px)));
  c = mix(c, vec3<f32>(0.012, 0.050, 0.060), clamp(tenth, 0.0, 1.0) * keep * 0.9 * (1.0 - smoothstep(0.8, 1.7, px)));

  c = mix(c, mix(tint * 0.15, tint, smoothstep(0.6, 1.8, gap)), f.shape.y);
  let direct = sun.y * mix(1.0, lit(v.world, vec3<f32>(0.0, 1.0, 0.0)), depth);
  return encode(c * (0.34 + 0.80 * direct));
}

// The relief of the goal as a glass block. It shows only where it stands above the country itself.
@fragment
fn fs_glass(v: Top) -> @location(0) vec4<f32> {
  let level = f.ground.w - v.world.y / f.shape.z;
  let la = max(fwidth(level), 1e-5);
  let px = v.dist / max(fwidth(v.dist), 1e-6);
  let edge = 1.0 - smoothstep(1.2, 2.8, px);
  var a = 0.20;
  if ((v.flags & RIM) != 0u) { a = max(a, 0.95 * edge); }
  if ((v.flags & WALL) != 0u) {
    a = max(a, 0.34);
    let sheet = floor(level + 0.0005);
    let tenth = 1.0 - step(0.5, sheet - floor(sheet / 10.0) * 10.0);
    a = a - 0.20 * tenth * smoothstep(2.4, 0.9, la) * (1.0 - edge);
  } else if ((v.flags & (INDEX_A | INDEX_B)) != 0u) {
    a = max(a, 0.45 * edge);
  }
  return vec4<f32>(encode(vec3<f32>(0.905, 0.880, 0.730)).rgb, a * f.glass.x);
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
