use crate::camera::{self, Camera};
use crate::mesh::{self, Vertex};
use crate::props::{self, Blend, Markers, PropVertex, Route};
use crate::{CORNERS, SEATS, STEP, to_ground, to_weights};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3};
use terraces_core::{Country, OFFICIAL, Subject, Terrain, Weights, leaders, rank_of};
use wgpu::util::DeviceExt;

const SHADOW: u32 = 2048;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth24Plus;
const SAMPLES: u32 = 4;
const FLOOR: u32 = 256;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view: [[f32; 4]; 4],
    sun: [[f32; 4]; 4],
    eye: [f32; 4],
    sun_dir: [f32; 4],
    shape: [f32; 4],
    melt: [f32; 4],
    ground: [f32; 4],
    plane: [[f32; 4]; 6],
    tint: [[f32; 4]; 6],
    glass: [f32; 4],
    seat: [[f32; 4]; 6],
}

/// Everything that can differ between two frames.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scene {
    pub camera: Camera,
    pub melt: f32,
    pub origin: Vec2,
    pub leader: f32,
    /// Rank of the sheet that lies on the ground.
    pub floor: f32,
    /// 0 is a flat sheet, 1 the full relief.
    pub rise: f32,
    /// Paint the sheets that the second subject has on top of the first: 0 or 1.
    pub gain: f32,
    /// How visible the glass relief of the goal is, 0 to 1.
    pub glass: f32,
    /// Several reliefs: 0 all in the middle, 1 each in its place.
    pub spread: f32,
    /// Draw the measuring rod beside several reliefs.
    pub rod: bool,
    pub you: Weights,
    pub walk: Option<(Weights, f32)>,
}

pub struct Relief {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    backend: wgpu::Backend,
    adapter: String,
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
    shadow: wgpu::TextureView,
    uniforms: wgpu::Buffer,
    frame_group: wgpu::BindGroup,
    shadow_group: wgpu::BindGroup,
    pipes: [wgpu::RenderPipeline; 6],
    terrain: wgpu::Buffer,
    terrain_len: u32,
    floor: wgpu::Buffer,
    glass: wgpu::Buffer,
    glass_len: u32,
    goal: Option<usize>,
    props: wgpu::Buffer,
    subjects: Option<[Subject; 2]>,
    /// Several countries at once, each before and after its reform. Empty for a single one.
    range: Vec<[Subject; 2]>,
    route: Option<(Weights, Route)>,
    leaders: Vec<([f32; 4], [f32; 4])>,
    ground: [f32; 3],
    all: &'static [Country],
}

impl Relief {
    pub async fn new(
        canvas: web_sys::HtmlCanvasElement,
        size: (u32, u32),
        only_webgl: bool,
        ground: u32,
        tints: &[u32],
        on_lost: impl Fn(String) + Send + 'static,
    ) -> Result<Self, String> {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends =
            if only_webgl { wgpu::Backends::GL } else { wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL };
        let instance = wgpu::util::new_instance_with_webgpu_detection(desc).await;
        let surface = instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas)).map_err(|e| e.to_string())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(|e| e.to_string())?;
        let info = adapter.get_info();
        let limits = if info.backend == wgpu::Backend::Gl {
            wgpu::Limits::downlevel_webgl2_defaults()
        } else {
            wgpu::Limits::default()
        };
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_limits: limits.using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await
            .map_err(|e| e.to_string())?;
        device.set_device_lost_callback(move |reason, text| {
            if reason != wgpu::DeviceLostReason::Destroyed {
                on_lost(text);
            }
        });
        // A driver that rejects a shader reports it here instead of drawing nothing.
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let mut config = surface
            .get_default_config(&adapter, size.0.max(1), size.1.max(1))
            .ok_or("the canvas has no usable format")?;
        // Colour is encoded in the shader, the same way on both backends.
        config.format = config.format.remove_srgb_suffix();
        config.view_formats.clear();
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("relief"),
            source: wgpu::ShaderSource::Wgsl(include_str!("relief.wgsl").into()),
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame"),
            size: size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let frame_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        });
        let shadow = target(&device, "shadow", DEPTH, (SHADOW, SHADOW), 1, wgpu::TextureUsages::TEXTURE_BINDING);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let frame_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame"),
            layout: &frame_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniforms.as_entire_binding() }],
        });
        let shadow_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow"),
            layout: &shadow_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&shadow) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) },
            ],
        });

        let terrain_attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32, 3 => Uint32];
        let prop_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x4];
        let pipe = |label: &str, vs: &str, fs: Option<&str>| {
            let is_prop = vs.contains("prop");
            // The hidden part of the route shines through the hill.
            let through = fs == Some("fs_hidden");
            let glass = fs == Some("fs_glass");
            let with_shadow = [Some(&frame_layout), Some(&shadow_layout)];
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: if fs.is_some() { &with_shadow } else { &with_shadow[..1] },
                immediate_size: 0,
            });
            let targets = [Some(wgpu::ColorTargetState {
                format: config.format,
                blend: (through || glass).then_some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })];
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: if is_prop { size_of::<PropVertex>() } else { size_of::<Vertex>() } as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: if is_prop { &prop_attrs } else { &terrain_attrs },
                    })],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(!through),
                    depth_compare: Some(if through {
                        wgpu::CompareFunction::Greater
                    } else {
                        wgpu::CompareFunction::LessEqual
                    }),
                    stencil: Default::default(),
                    bias: match fs {
                        // Where both reliefs are equally high, the country itself is shown.
                        Some("fs_glass") => wgpu::DepthBiasState { constant: 8, slope_scale: 0.6, clamp: 0.0 },
                        Some(_) => Default::default(),
                        None => wgpu::DepthBiasState { constant: 2, slope_scale: 1.6, clamp: 0.0 },
                    },
                }),
                multisample: wgpu::MultisampleState {
                    count: if fs.is_some() { SAMPLES } else { 1 },
                    ..Default::default()
                },
                fragment: fs.map(|entry| wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: &targets,
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let pipes = [
            pipe("terrain shadow", "vs_shadow", None),
            pipe("props shadow", "vs_prop_shadow", None),
            pipe("terrain", "vs", Some("fs")),
            pipe("props", "vs_prop", Some("fs_prop")),
            pipe("hidden route", "vs_prop", Some("fs_hidden")),
            pipe("glass", "vs", Some("fs_glass")),
        ];

        let (color, depth) = screen(&device, &config);
        let g = |x: f32, z: f32| Vertex { pos: [x, z], rank: [mesh::BASE; 2], dist: 1.0, flags: FLOOR };
        let e = 14.0;
        let floor = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("floor"),
            contents: bytemuck::cast_slice(&[g(-e, -e), g(-e, e), g(e, e), g(-e, -e), g(e, e), g(e, -e)]),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let empty = |label| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: 480,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let all = terraces_core::countries();
        let planes = leaders(all)
            .iter()
            .zip(tints)
            .take(6)
            .map(|(l, tint)| {
                let [r, g, b] = props::hex(*tint);
                (plane(all[l.country].poles), [r, g, b, 1.0])
            })
            .collect();
        let (terrain, props_buf, glass) = (empty("terrain"), empty("props"), empty("glass"));
        if let Some(e) = scope.pop().await {
            return Err(e.to_string());
        }
        Ok(Self {
            surface,
            queue,
            config,
            backend: info.backend,
            adapter: info.name,
            color,
            depth,
            shadow,
            uniforms,
            frame_group,
            shadow_group,
            pipes,
            terrain,
            terrain_len: 0,
            floor,
            glass,
            glass_len: 0,
            goal: None,
            props: props_buf,
            subjects: None,
            range: Vec::new(),
            route: None,
            leaders: planes,
            ground: props::hex(ground),
            all,
            device,
        })
    }

    /// Watch for errors until [`Relief::end_check`].
    pub fn begin_check(&self) -> wgpu::ErrorScopeGuard {
        self.device.push_error_scope(wgpu::ErrorFilter::Validation)
    }

    pub async fn end_check(scope: wgpu::ErrorScopeGuard) -> Result<(), String> {
        scope.pop().await.map_or(Ok(()), |e| Err(e.to_string()))
    }

    pub fn backend(&self) -> &'static str {
        if self.backend == wgpu::Backend::BrowserWebGpu { "WebGPU" } else { "WebGL2" }
    }

    pub fn adapter(&self) -> &str {
        &self.adapter
    }

    pub fn size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    pub fn aspect(&self) -> f32 {
        self.config.width as f32 / self.config.height as f32
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        let max = self.device.limits().max_texture_dimension_2d;
        let (w, h) = (w.clamp(1, max), h.clamp(1, max));
        if (w, h) != self.size() {
            (self.config.width, self.config.height) = (w, h);
            self.surface.configure(&self.device, &self.config);
            (self.color, self.depth) = screen(&self.device, &self.config);
        }
    }

    /// Triangles in the current terrain.
    pub fn triangles(&self) -> u32 {
        self.terrain_len / 3
    }

    /// The pair that stands on the stage now.
    pub fn shown(&self) -> Option<[Subject; 2]> {
        self.subjects
    }

    /// Takes a terrain that was cut elsewhere, as the bytes of its vertices.
    pub fn adopt(&mut self, a: Subject, b: Subject, vertices: &[u8]) {
        self.terrain_len = (vertices.len() / size_of::<Vertex>()) as u32;
        upload(&self.device, &self.queue, &mut self.terrain, vertices);
        self.subjects = Some([a, b]);
        self.range.clear();
        self.route = None;
    }

    /// Up to five countries side by side.
    pub fn set_range(&mut self, range: Vec<[Subject; 2]>) {
        if self.range == range {
            return;
        }
        let mut all = Vec::new();
        for (i, [before, after]) in range.iter().take(SEATS.len()).enumerate() {
            let mut one = mesh::build(self.all, &Terrain::pair(self.all, *before, *after));
            mesh::seat(&mut one, i as u32 + 1);
            all.extend(one);
        }
        self.terrain_len = all.len() as u32;
        upload(&self.device, &self.queue, &mut self.terrain, bytemuck::cast_slice(&all));
        self.range = range;
        self.subjects = None;
        self.route = None;
    }

    /// Rank and point above the relief of one country of the range.
    pub fn above_seat(&self, s: &Scene, i: usize, lift: f32) -> Option<Vec3> {
        let ranks = self.range.get(i)?.map(|c| rank_of(self.all, &c, s.you));
        let local = to_ground(s.you);
        Some(crate::on_ground(local + SEATS[i] * s.spread, Self::blend(s).height(local, ranks) + lift))
    }

    /// True when the terrain was rebuilt.
    pub fn set_subjects(&mut self, a: Subject, b: Subject) -> bool {
        if self.subjects == Some([a, b]) {
            return false;
        }
        let mesh = mesh::build(self.all, &Terrain::pair(self.all, a, b));
        self.terrain_len = mesh.len() as u32;
        upload(&self.device, &self.queue, &mut self.terrain, bytemuck::cast_slice(&mesh));
        self.subjects = Some([a, b]);
        self.range.clear();
        self.route = None;
        true
    }

    /// The country whose relief stands over this one as glass.
    pub fn set_goal(&mut self, goal: Option<usize>) {
        if self.goal == goal {
            return;
        }
        let mesh = goal.map_or_else(Vec::new, |g| mesh::build(self.all, &Terrain::single(self.all, g)));
        self.glass_len = mesh.len() as u32;
        if !mesh.is_empty() {
            upload(&self.device, &self.queue, &mut self.glass, bytemuck::cast_slice(&mesh));
        }
        self.goal = goal;
    }

    /// Point above the glass relief of the goal.
    pub fn above_goal(&self, s: &Scene, w: Weights, lift: f32) -> Option<Vec3> {
        let rank = rank_of(self.all, &Subject::from(self.goal?), w);
        let p = to_ground(w);
        Some(crate::on_ground(p, crate::height(f32::from(rank), s.floor) * s.rise + lift))
    }

    fn blend(s: &Scene) -> Blend {
        Blend { melt: s.melt, origin: s.origin, leader: s.leader, floor: s.floor, rise: s.rise }
    }

    fn ranks(&self, w: Weights) -> [u16; 2] {
        self.subjects.map_or([1; 2], |s| s.map(|c| rank_of(self.all, &c, w)))
    }

    /// Height of the surface under a ground point, `None` outside the map.
    fn surface_y(&self, s: &Scene, p: Vec2) -> Option<f32> {
        let w = to_weights(p);
        w.iter().all(|v| *v >= -1e-6).then(|| Self::blend(s).height(p, self.ranks(w)))
    }

    /// Weights under a screen position, 0 to 1 from the top left.
    pub fn pick(&self, s: &Scene, at: Vec2) -> Option<Weights> {
        let vp = s.camera.view_proj(self.aspect());
        camera::pick(&vp, at, crate::height(1.0, s.floor) * s.rise, |p| self.surface_y(s, p)).map(to_weights)
    }

    pub fn project(&self, s: &Scene, p: Vec3) -> Option<Vec2> {
        camera::project(&s.camera.view_proj(self.aspect()), p)
    }

    /// Point above the surface where a label belongs.
    pub fn above(&self, s: &Scene, w: Weights, lift: f32) -> Vec3 {
        let p = to_ground(w);
        crate::on_ground(p, self.surface_y(s, p).unwrap_or(0.0) + lift)
    }

    pub fn draw(&mut self, s: &Scene) {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            _ => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
        };
        let blend = Self::blend(s);
        if let Some((to, _)) = s.walk
            && let Some(subjects) = self.subjects
            && self.route.as_ref().is_none_or(|(w, _)| *w != to)
        {
            self.route = Some((to, Route::new(self.all, subjects, OFFICIAL, to)));
        }
        let view = (s.camera.eye() - s.camera.target).normalize();
        let (markers, route_len) = if self.range.is_empty() {
            props::build(
                &Markers {
                    route: s.walk.and(self.route.as_ref()).map(|(_, r)| r),
                    walked: s.walk.map_or(0.0, |(_, t)| t),
                    you: to_ground(s.you),
                    you_rank: self.ranks(s.you),
                    published: to_ground(OFFICIAL),
                    published_rank: self.ranks(OFFICIAL),
                    rod: s.camera.pitch < 1.2 && s.rise > 0.3,
                    view,
                },
                &blend,
            )
        } else {
            let pins: Vec<Vec3> = (0..self.range.len()).filter_map(|i| self.above_seat(s, i, 0.0)).collect();
            (props::build_range(&pins, s.rod.then(|| props::range_rod(s.camera.yaw)), view, &blend), 0)
        };
        upload(&self.device, &self.queue, &mut self.props, bytemuck::cast_slice(&markers));

        let sun_dir = Vec3::new(-0.62, 0.72, 0.30).normalize();
        let mid = Vec3::new(0.0, 0.40, 0.1);
        // The light has to cover everything that stands on the ground.
        let span = 1.0 + 1.7 * s.spread;
        let half = 1.75 * span;
        let sun = Mat4::orthographic_rh(-half, half, -half, half, 0.1, 9.0 * span)
            * Mat4::look_at_rh(mid + sun_dir * 4.5 * span, mid, Vec3::Y);
        let mut u = Uniforms {
            view: s.camera.view_proj(self.aspect()).to_cols_array_2d(),
            sun: sun.to_cols_array_2d(),
            eye: s.camera.eye().extend(s.gain).into(),
            // The long shadow on the ground belongs to the side view.
            sun_dir: sun_dir.extend((s.camera.pitch.cos() * 2.5).clamp(0.12, 1.0)).into(),
            shape: [s.melt, s.leader, STEP * s.rise.max(0.004), self.leaders.len() as f32],
            melt: [s.origin.x, s.origin.y, 1.3, 2.0],
            ground: [self.ground[0], self.ground[1], self.ground[2], s.floor + 1.0],
            plane: [[0.0; 4]; 6],
            tint: [[0.0; 4]; 6],
            glass: [s.glass, s.spread, 0.0, 0.0],
            seat: [[0.0; 4]; 6],
        };
        for (i, (p, t)) in self.leaders.iter().enumerate() {
            u.plane[i] = *p;
            u.tint[i] = *t;
        }
        for (i, p) in SEATS.iter().enumerate() {
            u.seat[i + 1] = [p.x, p.y, 0.0, 0.0];
        }
        self.queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&u));

        let view = frame.texture.create_view(&Default::default());
        let mut enc = self.device.create_command_encoder(&Default::default());
        let depth = |view| {
            Some(wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            })
        };
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow"),
                depth_stencil_attachment: depth(&self.shadow),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.frame_group, &[]);
            pass.set_pipeline(&self.pipes[0]);
            pass.set_vertex_buffer(0, self.terrain.slice(..));
            pass.draw(0..self.terrain_len, 0..1);
            pass.set_pipeline(&self.pipes[1]);
            pass.set_vertex_buffer(0, self.props.slice(..));
            pass.draw(0..markers.len() as u32, 0..1);
        }
        {
            // The target stores encoded colour, so the background must be encoded as well.
            let [r, g, b] = self.ground.map(|v| f64::from(props::encode(v)));
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("main"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.color,
                    depth_slice: None,
                    resolve_target: Some(&view),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a: 1.0 }),
                        store: wgpu::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: depth(&self.depth),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.frame_group, &[]);
            pass.set_bind_group(1, &self.shadow_group, &[]);
            pass.set_pipeline(&self.pipes[2]);
            pass.set_vertex_buffer(0, self.terrain.slice(..));
            pass.draw(0..self.terrain_len, 0..1);
            pass.set_vertex_buffer(0, self.floor.slice(..));
            pass.draw(0..6, 0..1);
            pass.set_pipeline(&self.pipes[3]);
            pass.set_vertex_buffer(0, self.props.slice(..));
            pass.draw(0..markers.len() as u32, 0..1);
            if route_len > 0 {
                pass.set_pipeline(&self.pipes[4]);
                pass.draw(0..route_len, 0..1);
            }
            if self.glass_len > 0 && s.glass > 0.0 {
                pass.set_pipeline(&self.pipes[5]);
                pass.set_vertex_buffer(0, self.glass.slice(..));
                pass.draw(0..self.glass_len, 0..1);
            }
        }
        self.queue.submit([enc.finish()]);
        self.queue.present(frame);
    }
}

fn upload(device: &wgpu::Device, queue: &wgpu::Queue, buffer: &mut wgpu::Buffer, data: &[u8]) {
    if buffer.size() < data.len() as u64 {
        *buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("vertices"),
            size: (data.len() as u64).next_power_of_two(),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
    }
    queue.write_buffer(buffer, 0, data);
}

fn target(
    device: &wgpu::Device,
    label: &str,
    format: wgpu::TextureFormat,
    (width, height): (u32, u32),
    sample_count: u32,
    extra: wgpu::TextureUsages,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            texture_binding_view_dimension: None,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | extra,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

fn screen(device: &wgpu::Device, c: &wgpu::SurfaceConfiguration) -> (wgpu::TextureView, wgpu::TextureView) {
    let none = wgpu::TextureUsages::empty();
    (
        target(device, "color", c.format, (c.width, c.height), SAMPLES, none),
        target(device, "depth", DEPTH, (c.width, c.height), SAMPLES, none),
    )
}

/// Score of a country as a plane over the ground: `a * x + b * z + c`.
fn plane(poles: [f64; 3]) -> [f32; 4] {
    let p = poles.map(|v| v as f32);
    let a = (p[2] - p[1]) / 2.0;
    let mid = (p[1] + p[2]) / 2.0;
    let b = (p[0] - mid) / (CORNERS[0].y - CORNERS[1].y);
    [a, b, mid - b * CORNERS[1].y, 0.0]
}
