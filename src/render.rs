//! The GPU side. One frame is four passes over a low-res picture, then an optional stretch to the window:
//!
//! 1. `slices`  every slice of every object, one instanced quad each, into colour + info + depth
//! 2. `lamps`   1/8 size: which blocks hold glowing pixels
//! 3. `spread`  1/8 size: the same, widened, so the next pass knows where a halo can reach
//! 4. `light`   lighting, outline, halo, ground and shadows, per pixel
//!
//! The picture is low-res on purpose: one picture pixel is one slice pixel, as in the skill's viewer.

use crate::assets::{Assets, ATLAS_W};
use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

const COLOUR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const INFO: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Uint;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const LAMPS: wgpu::TextureFormat = wgpu::TextureFormat::R8Uint;

/// Lifts are divided by this to make a depth, so nothing may be raised further than this many px.
pub const DEPTH_RANGE: f32 = 1024.0;
pub const FLAG_SHADOW: i16 = 256;
/// Room in `Globals` for things that push swaying objects aside.
pub const MAX_PUSHERS: usize = 16;

/// One slice on screen. 64 bytes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Instance {
    /// The object's place in the world.
    pub anchor: [f32; 2],
    /// This slice's pivot relative to the object's pivot, in slice px (zero for the body).
    pub part: [f32; 2],
    /// cos, sin of the object's turn on screen, then cos, sin of this slice's turn.
    pub rot: [f32; 4],
    /// Lift in px (for a shadow: its offset), the object's animation time, depth, and bend: how many px this slice
    /// moves sideways when the wind or a pusher leans its object right over (0 for anything that does not sway).
    pub ltd: [f32; 4],
    /// x, y in the atlas and width, height of the trimmed slice.
    pub rect: [u16; 4],
    /// Trimmed rectangle's corner relative to the pivot (x, y), height, flags: blink base | light scale << 6 | shadow.
    pub misc: [i16; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Globals {
    /// Picture width, height, squash, unused.
    pub view: [f32; 4],
    /// Camera centre x, y in the world, cos and sin of its turn.
    pub cam: [f32; 4],
    /// Light direction x, y on screen, outline on, lighting on.
    pub light: [f32; 4],
    /// 0 flat colour / 1 city streets, street pitch x, y, unused.
    pub ground: [f32; 4],
    /// Block width, height, unused.
    pub ground2: [f32; 4],
    /// Flat ground colour, 0..255.
    pub bg: [f32; 4],
    /// World width, height.
    pub world: [f32; 4],
    /// Wind direction x, y in the world (length 1), strength (how far a full gust leans a swaying top, 0..1), time in seconds.
    pub wind: [f32; 4],
    /// Gust length in px (crest to crest), gust speed in px a second, number of pushers in use, unused.
    pub wind2: [f32; 4],
    /// Things swaying objects lean away from: x, y in the world, radius in px, strength (1 leans a top right over).
    pub pushers: [[f32; 4]; MAX_PUSHERS],
    pub blink: [[f32; 4]; 128],
}

pub async fn open_gpu(instance: &wgpu::Instance, surface: Option<&wgpu::Surface<'_>>) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue), String> {
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: surface,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        })
        .await
        .map_err(|e| format!("no graphics adapter: {e}"))?;
    let features = adapter.features() & wgpu::Features::TIMESTAMP_QUERY;
    let limits = wgpu::Limits { max_texture_dimension_2d: adapter.limits().max_texture_dimension_2d, ..Default::default() };
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor { label: None, required_features: features, required_limits: limits, ..Default::default() })
        .await
        .map_err(|e| format!("no graphics device: {e}"))?;
    Ok((adapter, device, queue))
}

struct Targets {
    size: (u32, u32),
    colour: wgpu::TextureView,
    info: wgpu::TextureView,
    depth: wgpu::TextureView,
    lamps: wgpu::TextureView,
    spread: wgpu::TextureView,
    picture: wgpu::Texture,
    picture_view: wgpu::TextureView,
    lamps_bind: wgpu::BindGroup,
    spread_bind: wgpu::BindGroup,
    light_bind: wgpu::BindGroup,
    blit_bind: [wgpu::BindGroup; 2],
}

pub struct Renderer {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    globals: wgpu::Buffer,
    instances: wgpu::Buffer,
    capacity: usize,
    slices_bind: wgpu::BindGroup,
    slices: wgpu::RenderPipeline,
    lamps: wgpu::RenderPipeline,
    spread: wgpu::RenderPipeline,
    light: wgpu::RenderPipeline,
    blit: Option<wgpu::RenderPipeline>,
    layouts: [wgpu::BindGroupLayout; 4],
    samplers: [wgpu::Sampler; 2],
    targets: Targets,
    /// Timestamp queries around the four passes, when the adapter has them.
    timing: Option<(wgpu::QuerySet, wgpu::Buffer, wgpu::Buffer)>,
    pub max_size: u32,
}

fn tex_entry(binding: u32, sample_type: wgpu::TextureSampleType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture { sample_type, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
        count: None,
    }
}

fn uniform_entry() -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
        count: None,
    }
}

fn target(format: wgpu::TextureFormat) -> Option<wgpu::ColorTargetState> {
    Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })
}

fn full_screen(
    device: &wgpu::Device, label: &str, layout: &wgpu::BindGroupLayout, module: &wgpu::ShaderModule, entry: &str, format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: &[Some(layout)], immediate_size: 0 });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&pl),
        vertex: wgpu::VertexState { module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState { module, entry_point: Some(entry), compilation_options: Default::default(), targets: &[target(format)] }),
        multiview_mask: None,
        cache: None,
    })
}

fn colour_pass<'a>(
    encoder: &'a mut wgpu::CommandEncoder, view: &'a wgpu::TextureView, timing: &'a Option<(wgpu::QuerySet, wgpu::Buffer, wgpu::Buffer)>, slot: u32,
) -> wgpu::RenderPass<'a> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: stamps(timing, slot),
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

fn stamps(timing: &Option<(wgpu::QuerySet, wgpu::Buffer, wgpu::Buffer)>, slot: u32) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
    timing.as_ref().map(|(set, _, _)| wgpu::RenderPassTimestampWrites {
        query_set: set,
        beginning_of_pass_write_index: Some(slot * 2),
        end_of_pass_write_index: Some(slot * 2 + 1),
    })
}

impl Renderer {
    pub fn new(
        adapter: &wgpu::Adapter, device: wgpu::Device, queue: wgpu::Queue, assets: &Assets, window_format: Option<wgpu::TextureFormat>, size: (u32, u32),
    ) -> Result<Self, String> {
        let max_size = device.limits().max_texture_dimension_2d;
        if assets.atlas_h > max_size {
            return Err(format!("the atlas is {} px tall, this adapter allows {max_size}", assets.atlas_h));
        }
        let float = wgpu::TextureSampleType::Float { filterable: false };
        let uint = wgpu::TextureSampleType::Uint;
        let bgl = |label: &str, entries: &[wgpu::BindGroupLayoutEntry]| device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries });
        let slices_layout = bgl("slices", &[uniform_entry(), tex_entry(1, float)]);
        let lamps_layout = bgl("lamps", &[tex_entry(2, uint)]);
        let spread_layout = bgl("spread", &[tex_entry(3, uint)]);
        let light_layout = bgl("light", &[uniform_entry(), tex_entry(1, float), tex_entry(2, uint), tex_entry(3, uint)]);
        let blit_layout = bgl(
            "blit",
            &[
                tex_entry(0, wgpu::TextureSampleType::Float { filterable: true }),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        );

        let slices_module = device.create_shader_module(wgpu::include_wgsl!("shaders/slices.wgsl"));
        let light_module = device.create_shader_module(wgpu::include_wgsl!("shaders/light.wgsl"));
        let blit_module = device.create_shader_module(wgpu::include_wgsl!("shaders/blit.wgsl"));

        let attributes = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4, 4 => Uint16x4, 5 => Sint16x4];
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("slices"), bind_group_layouts: &[Some(&slices_layout)], immediate_size: 0 });
        let slices = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("slices"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &slices_module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Instance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attributes,
                })],
            },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &slices_module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[target(COLOUR), target(INFO)],
            }),
            multiview_mask: None,
            cache: None,
        });
        let lamps = full_screen(&device, "lamps", &lamps_layout, &light_module, "fs_lamps", LAMPS);
        let spread = full_screen(&device, "spread", &spread_layout, &light_module, "fs_spread", LAMPS);
        let light = full_screen(&device, "light", &light_layout, &light_module, "fs_light", COLOUR);
        let blit = window_format.map(|f| full_screen(&device, "blit", &blit_layout, &blit_module, "fs", f));

        let atlas = device.create_texture_with_data(
            &queue,
            &wgpu::TextureDescriptor {
                label: Some("atlas"),
                size: wgpu::Extent3d { width: ATLAS_W, height: assets.atlas_h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &assets.atlas,
        );
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let slices_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("slices"),
            layout: &slices_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: globals.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&atlas.create_view(&Default::default())) },
            ],
        });
        let sampler = |filter| {
            device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: filter, min_filter: filter, ..Default::default() })
        };
        let samplers = [sampler(wgpu::FilterMode::Nearest), sampler(wgpu::FilterMode::Linear)];
        let capacity = 1 << 16;
        let instances = Self::instance_buffer(&device, capacity);
        let timing = adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY).then(|| {
            let set = device.create_query_set(&wgpu::QuerySetDescriptor { label: None, ty: wgpu::QueryType::Timestamp, count: 8 });
            let buffer = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 64, usage, mapped_at_creation: false });
            (set, buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC), buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ))
        });
        let layouts = [lamps_layout, spread_layout, light_layout, blit_layout];
        let targets = Self::targets(&device, &layouts, &globals, &samplers, size);
        Ok(Renderer { device, queue, globals, instances, capacity, slices_bind, slices, lamps, spread, light, blit, layouts, samplers, targets, timing, max_size })
    }

    fn instance_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("instances"),
            size: (capacity * std::mem::size_of::<Instance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn targets(device: &wgpu::Device, layouts: &[wgpu::BindGroupLayout; 4], globals: &wgpu::Buffer, samplers: &[wgpu::Sampler; 2], size: (u32, u32)) -> Targets {
        let make = |label: &str, format, w: u32, h: u32, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        let drawn = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        let (w, h) = size;
        let (sw, sh) = (w.div_ceil(8), h.div_ceil(8));
        let view = |t: &wgpu::Texture| t.create_view(&Default::default());
        let colour = view(&make("colour", COLOUR, w, h, drawn));
        let info = view(&make("info", INFO, w, h, drawn));
        let depth = view(&make("depth", DEPTH, w, h, wgpu::TextureUsages::RENDER_ATTACHMENT));
        let lamps = view(&make("lamps", LAMPS, sw, sh, drawn));
        let spread = view(&make("spread", LAMPS, sw, sh, drawn));
        let picture = make("picture", COLOUR, w, h, drawn | wgpu::TextureUsages::COPY_SRC);
        let picture_view = view(&picture);
        fn tex(binding: u32, v: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
            wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(v) }
        }
        let bind = |layout: &wgpu::BindGroupLayout, entries: &[wgpu::BindGroupEntry]| device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries });
        let lamps_bind = bind(&layouts[0], &[tex(2, &info)]);
        let spread_bind = bind(&layouts[1], &[tex(3, &lamps)]);
        let light_bind = bind(
            &layouts[2],
            &[wgpu::BindGroupEntry { binding: 0, resource: globals.as_entire_binding() }, tex(1, &colour), tex(2, &info), tex(3, &spread)],
        );
        let blit = |s: &wgpu::Sampler| bind(&layouts[3], &[tex(0, &picture_view), wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(s) }]);
        let blit_bind = [blit(&samplers[0]), blit(&samplers[1])];
        Targets { size, colour, info, depth, lamps, spread, picture, picture_view, lamps_bind, spread_bind, light_bind, blit_bind }
    }

    /// Size of the low-res picture.
    pub fn size(&self) -> (u32, u32) {
        self.targets.size
    }

    pub fn resize(&mut self, size: (u32, u32)) {
        let size = (size.0.clamp(1, self.max_size), size.1.clamp(1, self.max_size));
        if size != self.targets.size {
            self.targets = Self::targets(&self.device, &self.layouts, &self.globals, &self.samplers, size);
        }
    }

    /// Draws one frame into the low-res picture and, when `window` is given, stretches it over that view.
    pub fn draw(&mut self, globals: &Globals, instances: &[Instance], window: Option<(&wgpu::TextureView, bool)>) {
        self.queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(globals));
        if instances.len() > self.capacity {
            self.capacity = instances.len().next_power_of_two();
            self.instances = Self::instance_buffer(&self.device, self.capacity);
        }
        self.queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(instances));

        let mut encoder = self.device.create_command_encoder(&Default::default());
        let t = &self.targets;
        {
            let clear = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("slices"),
                color_attachments: &[
                    Some(wgpu::RenderPassColorAttachment { view: &t.colour, depth_slice: None, resolve_target: None, ops: clear }),
                    Some(wgpu::RenderPassColorAttachment { view: &t.info, depth_slice: None, resolve_target: None, ops: clear }),
                ],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &t.depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                timestamp_writes: stamps(&self.timing, 0),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if !instances.is_empty() {
                pass.set_pipeline(&self.slices);
                pass.set_bind_group(0, &self.slices_bind, &[]);
                pass.set_vertex_buffer(0, self.instances.slice(..));
                pass.draw(0..4, 0..instances.len() as u32);
            }
        }
        for (slot, view, pipeline, bind) in [
            (1, &t.lamps, &self.lamps, &t.lamps_bind),
            (2, &t.spread, &self.spread, &t.spread_bind),
            (3, &t.picture_view, &self.light, &t.light_bind),
        ] {
            let mut pass = colour_pass(&mut encoder, view, &self.timing, slot);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, bind, &[]);
            pass.draw(0..3, 0..1);
        }
        if let (Some((view, smooth)), Some(blit)) = (window, &self.blit) {
            let mut pass = colour_pass(&mut encoder, view, &None, 0);
            pass.set_pipeline(blit);
            pass.set_bind_group(0, &t.blit_bind[smooth as usize], &[]);
            pass.draw(0..3, 0..1);
        }
        if let Some((set, resolve, read)) = &self.timing {
            encoder.resolve_query_set(set, 0..8, resolve, 0);
            encoder.copy_buffer_to_buffer(resolve, 0, read, 0, 64);
        }
        self.queue.submit([encoder.finish()]);
    }

    /// Blocks until the GPU has finished everything submitted so far.
    pub fn wait(&self) {
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }

    /// Milliseconds the GPU spent in the slices, lamps, spread and light passes of the last frame. Blocks.
    pub fn pass_times(&self) -> Option<[f32; 4]> {
        let (_, _, read) = self.timing.as_ref()?;
        read.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        self.wait();
        let mut out = [0f32; 4];
        {
            let view = read.slice(..).get_mapped_range().expect("timing buffer is mapped");
            let ticks: &[u64] = bytemuck::cast_slice(&view);
            let ns = self.queue.get_timestamp_period();
            for (n, o) in out.iter_mut().enumerate() {
                *o = ticks[n * 2 + 1].wrapping_sub(ticks[n * 2]) as f32 * ns / 1e6;
            }
        }
        read.unmap();
        Some(out)
    }

    /// The finished low-res picture as RGBA bytes. Blocks.
    pub fn read_picture(&self) -> Vec<u8> {
        let (w, h) = self.targets.size;
        let stride = (w * 4).div_ceil(256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (stride * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &self.targets.picture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(stride), rows_per_image: Some(h) } },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.queue.submit([encoder.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        self.wait();
        let view = buffer.slice(..).get_mapped_range().expect("picture buffer is mapped");
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h as usize {
            out.extend_from_slice(&view[y * stride as usize..y * stride as usize + (w * 4) as usize]);
        }
        out
    }
}

pub fn write_png(path: &std::path::Path, rgba: &[u8], w: u32, h: u32) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())
}
