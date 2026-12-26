//! What is drawn over the hunt: pictures of the original, texts, and the view through a scope.

use dh2_preview::scene::Any;
use std::collections::HashMap;
use wgpu::util::DeviceExt;

pub type Color = [f32; 4];
pub const WHITE: Color = [1.0; 4];

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Quad {
    rect: [f32; 4],
    uv: [f32; 4],
    color: Color,
    /// What the shader does, and how far it is turned.
    more: [f32; 4],
}

const FILL: f32 = 0.0;
const LETTER: f32 = 1.0;
const ENLARGED: f32 = 2.0;
const PLAIN: f32 = 3.0;
const SCOPE: f32 = 4.0;
const BINOCULARS: f32 = 5.0;
const SHAPE: f32 = 6.0;
const DISC: f32 = 7.0;
const FADING: f32 = 8.0;
const POINTER: f32 = 9.0;
const TAB: f32 = 10.0;
const CONE: f32 = 11.0;
const SMALL: f32 = 12.0;
const FIRE: f32 = 13.0;

/// Width and height of the picture with all letters.
const SHEET: u32 = 2048;

/// A picture on the graphics card.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Image {
    id: usize,
    pub width: f32,
    pub height: f32,
    /// Large enough already, with soft edges of its own.
    pub fine: bool,
}

struct Letter {
    uv: [f32; 4],
    /// Left, top and size from the pen on the base line.
    at: [f32; 4],
    advance: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Middle,
    Right,
}

pub struct Overlay {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    screen: (wgpu::Buffer, wgpu::BindGroup),
    images: Vec<(wgpu::Texture, wgpu::BindGroup)>,
    quads: Vec<(usize, Quad)>,
    font: fontdue::Font,
    letters: HashMap<(char, u32), Letter>,
    /// Where the next letter goes on the sheet, and how high the row is.
    pen: [u32; 3],
}

impl Overlay {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Any<Overlay> {
        let fonts = std::env::var_os("WINDIR").map_or("C:\\Windows".into(), std::path::PathBuf::from).join("Fonts");
        let data = ["seguisb.ttf", "segoeui.ttf", "arial.ttf"].iter().find_map(|f| std::fs::read(fonts.join(f)).ok()).ok_or("Windows has no Segoe UI and no Arial")?;
        let font = fontdue::Font::from_bytes(data, fontdue::FontSettings::default())?;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(include_str!("overlay.wgsl").into()) });
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: both, ty, count: None };
        let layout = |entries: &[_]| device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries });
        let screen_layout = layout(&[entry(0, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None })]);
        let picture_layout = layout(&[
            entry(0, wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }),
            entry(1, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
        ]);
        let size = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &screen_layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: size.as_entire_binding() }] });
        const QUAD: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("overlay"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&screen_layout), Some(&picture_layout)], immediate_size: 0 })),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout { array_stride: size_of::<Quad>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &QUAD })],
            },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        let mut o = Overlay {
            device: device.clone(),
            queue: queue.clone(),
            pipeline,
            layout: picture_layout,
            sampler,
            screen: (size, group),
            images: Vec::new(),
            quads: Vec::new(),
            font,
            letters: HashMap::new(),
            pen: [0; 3],
        };
        o.image(SHEET, SHEET, &vec![0; (SHEET * SHEET * 4) as usize]);
        Ok(o)
    }

    /// A new picture: red, green, blue, and either 0 or 255 for what is there.
    pub fn image(&mut self, width: u32, height: u32, rgba: &[u8]) -> Image {
        let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let t = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&t.create_view(&Default::default())) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        });
        self.images.push((t, group));
        let i = Image { id: self.images.len() - 1, width: width as f32, height: height as f32, fine: false };
        self.write(i, rgba);
        i
    }

    /// Replaces what is on a picture.
    pub fn write(&self, i: Image, rgba: &[u8]) {
        self.write_at(i.id, [0, 0], [i.width as u32, i.height as u32], rgba);
    }

    fn write_at(&self, id: usize, [x, y]: [u32; 2], [width, height]: [u32; 2], rgba: &[u8]) {
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &self.images[id].0, mip_level: 0, origin: wgpu::Origin3d { x, y, z: 0 }, aspect: wgpu::TextureAspect::All },
            rgba,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 4), rows_per_image: None },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
    }

    fn quad(&mut self, id: usize, rect: [f32; 4], uv: [f32; 4], color: Color, mode: f32, turn: f32) {
        self.quads.push((id, Quad { rect, uv, color, more: [mode, turn, 0.0, 0.0] }));
    }

    pub fn fill(&mut self, rect: [f32; 4], color: Color) {
        self.quad(0, rect, [0.0; 4], color, FILL, 0.0);
    }

    /// Draws a small picture large. `rect` is left, top, right, bottom on the screen.
    pub fn enlarged(&mut self, i: Image, rect: [f32; 4], color: Color) {
        self.quad(i.id, rect, [0.0, 0.0, 1.0, 1.0], color, if i.fine { PLAIN } else { ENLARGED }, 0.0);
    }

    pub fn plain(&mut self, i: Image, rect: [f32; 4], color: Color, turn: f32) {
        self.quad(i.id, rect, [0.0, 0.0, 1.0, 1.0], color, PLAIN, turn);
    }

    pub fn scope(&mut self, size: [f32; 2], shown: f32) {
        self.quad(0, [0.0, 0.0, size[0], size[1]], [0.0; 4], [1.0, 1.0, 1.0, shown], SCOPE, 0.0);
    }

    pub fn binoculars(&mut self, size: [f32; 2], shown: f32) {
        self.quad(0, [0.0, 0.0, size[0], size[1]], [0.0; 4], [1.0, 1.0, 1.0, shown], BINOCULARS, 0.0);
    }

    fn drawn(&mut self, id: usize, rect: [f32; 4], uv: [f32; 4], color: Color, more: [f32; 4]) {
        self.quads.push((id, Quad { rect, uv, color, more }));
    }

    /// With round corners, and an edge `line` wide.
    pub fn shape(&mut self, rect: [f32; 4], color: Color, edge: Color, round: f32, line: f32) {
        self.drawn(0, rect, edge, color, [SHAPE, 0.0, round, line]);
    }

    /// The part `uv` of a picture in a circle.
    pub fn disc(&mut self, i: Image, rect: [f32; 4], uv: [f32; 4]) {
        self.drawn(i.id, rect, uv, WHITE, [DISC, 0.0, 0.0, 0.0]);
    }

    /// A strip whose ends fade.
    pub fn fading(&mut self, rect: [f32; 4], color: Color) {
        self.drawn(0, rect, [0.0; 4], color, [FADING, 0.0, 0.0, 0.0]);
    }

    /// An arrowhead, up and then turned to the right.
    pub fn pointer(&mut self, rect: [f32; 4], color: Color, turn: f32) {
        self.drawn(0, rect, [0.0; 4], color, [POINTER, turn, 0.0, 0.0]);
    }

    /// Narrower at the bottom, by `slant` for each pixel down.
    pub fn tab(&mut self, rect: [f32; 4], color: Color, slant: f32) {
        self.drawn(0, rect, [0.0; 4], color, [TAB, 0.0, slant, 0.0]);
    }

    /// What is seen from the middle, `half` to each side.
    pub fn cone(&mut self, rect: [f32; 4], color: Color, turn: f32, half: f32) {
        self.drawn(0, rect, [0.0; 4], color, [CONE, turn, half, 0.0]);
    }

    /// The part of a picture from `from` to `to`, of 1 across. The other way round if `to` is less.
    pub fn strip(&mut self, i: Image, rect: [f32; 4], from: f32, to: f32) {
        self.quad(i.id, rect, [from, 0.0, to, 1.0], WHITE, PLAIN, 0.0);
    }

    /// The fireplace of the main menu, from the picture that `menus.py` makes for it.
    pub fn fire(&mut self, i: Image, rect: [f32; 4], seconds: f32) {
        self.drawn(i.id, rect, [0.0, 0.0, 1.0, 1.0], WHITE, [FIRE, 0.0, seconds, 0.0]);
    }

    /// Draws a large picture small.
    pub fn small(&mut self, i: Image, rect: [f32; 4], color: Color) {
        self.drawn(i.id, rect, [0.0, 0.0, 1.0, 1.0], color, [SMALL, 0.0, 0.0, 0.0]);
    }

    fn letter(&mut self, c: char, px: u32) -> &Letter {
        if !self.letters.contains_key(&(c, px)) {
            let (m, cover) = self.font.rasterize(c, px as f32);
            let (w, h) = (m.width as u32, m.height as u32);
            if self.pen[0] + w + 1 > SHEET {
                self.pen = [0, self.pen[1] + self.pen[2] + 1, 0];
            }
            if self.pen[1] + h + 1 > SHEET {
                // Full, which takes many sizes of the window: start again.
                self.letters.clear();
                self.pen = [0; 3];
            }
            let [x, y, _] = self.pen;
            if w > 0 && h > 0 {
                let rgba: Vec<u8> = cover.iter().flat_map(|&a| [255, 255, 255, a]).collect();
                self.write_at(0, [x, y], [w, h], &rgba);
                self.pen = [x + w + 1, y, self.pen[2].max(h)];
            }
            let s = SHEET as f32;
            let uv = [x as f32 / s, y as f32 / s, (x + w) as f32 / s, (y + h) as f32 / s];
            let at = [m.xmin as f32, -(m.ymin as f32) - h as f32, w as f32, h as f32];
            self.letters.insert((c, px), Letter { uv, at, advance: m.advance_width });
        }
        &self.letters[&(c, px)]
    }

    pub fn width(&mut self, text: &str, px: f32) -> f32 {
        text.chars().map(|c| self.letter(c, px.round() as u32).advance).sum()
    }

    /// One line. `y` is the middle of its small letters, roughly.
    pub fn text(&mut self, text: &str, x: f32, y: f32, px: f32, color: Color, align: Align) {
        self.line(text, [x, y], px, color, align, 0.65);
    }

    /// The same without a shadow.
    pub fn letters(&mut self, text: &str, x: f32, y: f32, px: f32, color: Color, align: Align) {
        self.line(text, [x, y], px, color, align, 0.0);
    }

    fn line(&mut self, text: &str, [x, y]: [f32; 2], px: f32, color: Color, align: Align, shadow: f32) {
        let size = px.round().max(6.0) as u32;
        let width = self.width(text, px);
        let left = match align {
            Align::Left => x,
            Align::Middle => x - width / 2.0,
            Align::Right => x - width,
        }
        .round();
        let base = (y + px * 0.34).round();
        // A shadow first, so that it can be read over anything.
        let d = (px * 0.06).max(1.0).round();
        for (by, color) in [(d, [0.0, 0.0, 0.0, color[3] * shadow]), (0.0, color)].into_iter().filter(|c| c.1[3] > 0.0) {
            let mut pen = left + by;
            for c in text.chars() {
                let l = self.letter(c, size);
                let (uv, at, advance) = (l.uv, l.at, l.advance);
                let (x, y) = ((pen + at[0]).round(), base + by + at[1]);
                if at[2] > 0.0 {
                    self.quad(0, [x, y, x + at[2], y + at[3]], uv, color, LETTER, 0.0);
                }
                pen += advance;
            }
        }
    }

    /// Draws everything since the last time over `out`, or on black.
    pub fn draw(&mut self, out: &wgpu::TextureView, size: (u32, u32), clear: bool) {
        self.queue.write_buffer(&self.screen.0, 0, bytemuck::cast_slice(&[size.0 as f32, size.1 as f32, 0.0, 0.0]));
        let quads = std::mem::take(&mut self.quads);
        let data: Vec<Quad> = quads.iter().map(|q| q.1).collect();
        let mut e = self.device.create_command_encoder(&Default::default());
        {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: out,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: if clear { wgpu::LoadOp::Clear(wgpu::Color::BLACK) } else { wgpu::LoadOp::Load }, store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            if !data.is_empty() {
                let b = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&data), usage: wgpu::BufferUsages::VERTEX });
                p.set_pipeline(&self.pipeline);
                p.set_bind_group(0, &self.screen.1, &[]);
                p.set_vertex_buffer(0, b.slice(..));
                let mut start = 0;
                while start < quads.len() {
                    let id = quads[start].0;
                    let n = quads[start..].iter().take_while(|q| q.0 == id).count();
                    p.set_bind_group(1, &self.images[id].1, &[]);
                    p.draw(0..4, start as u32..(start + n) as u32);
                    start += n;
                }
            }
        }
        self.queue.submit([e.finish()]);
    }
}
