//! WGPU surface renderer with texture sampling and consecutive-texture batching.

use std::{collections::HashMap, path::Path, sync::Arc};

use bytemuck::cast_slice;
use wgpu::util::DeviceExt;
use winit::{dpi::PhysicalSize, window::Window};

use super::{
    backend::GraphicsBackend, frame::Frame, geometry::frame_batches, texture::TextureData,
};

const WHITE_TEXTURE_KEY: &str = "__htah_white";

struct GpuTexture {
    _texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    width: u32,
    height: u32,
}

pub struct WgpuRenderer {
    _instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    texture_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    textures: HashMap<String, GpuTexture>,
    size: PhysicalSize<u32>,
}

impl WgpuRenderer {
    pub async fn new(
        window: Arc<Window>,
        size: PhysicalSize<u32>,
        backend: GraphicsBackend,
    ) -> Result<Self, String> {
        if size.width == 0 || size.height == 0 {
            return Err("Cannot initialize WGPU with a zero-sized surface".to_owned());
        }

        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: backend.wgpu_backends(),
            ..Default::default()
        });

        let surface = instance
            .create_surface(window)
            .map_err(|error| format!("Failed to create WGPU surface: {error}"))?;

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .ok_or_else(|| {
                format!(
                    "No {} graphics adapter is available for this surface",
                    backend.name()
                )
            })?;

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("HTAH WGPU device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                    memory_hints: wgpu::MemoryHints::Performance,
                },
                None,
            )
            .await
            .map_err(|error| format!("Failed to create WGPU device: {error}"))?;

        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities
            .formats
            .iter()
            .copied()
            .find(wgpu::TextureFormat::is_srgb)
            .or_else(|| capabilities.formats.first().copied())
            .ok_or_else(|| "WGPU surface reported no supported texture formats".to_owned())?;
        let present_mode = if capabilities
            .present_modes
            .contains(&wgpu::PresentMode::Fifo)
        {
            wgpu::PresentMode::Fifo
        } else {
            *capabilities
                .present_modes
                .first()
                .ok_or_else(|| "WGPU surface reported no present modes".to_owned())?
        };
        let alpha_mode = *capabilities
            .alpha_modes
            .first()
            .ok_or_else(|| "WGPU surface reported no alpha modes".to_owned())?;

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("HTAH sprite texture layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("HTAH pixel-art sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("HTAH textured 2D shader"),
            source: wgpu::ShaderSource::Wgsl(
                include_str!("../../assets/shaders/basic.wgsl").into(),
            ),
        });

        const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
            wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4, 2 => Float32x2];
        let vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<super::geometry::Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRIBUTES,
        };
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("HTAH textured 2D pipeline layout"),
            bind_group_layouts: &[&texture_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("HTAH textured 2D triangle pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[vertex_layout],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let mut renderer = Self {
            _instance: instance,
            surface,
            device,
            queue,
            config,
            pipeline,
            texture_layout,
            sampler,
            textures: HashMap::new(),
            size,
        };
        renderer.upload_texture_rgba8(WHITE_TEXTURE_KEY, 1, 1, &[255, 255, 255, 255])?;
        Ok(renderer)
    }

    /// Decode a PNG/JPEG file and upload it under a stable key used by sprite commands.
    pub fn load_texture(
        &mut self,
        key: impl Into<String>,
        path: impl AsRef<Path>,
    ) -> Result<(), String> {
        let data = TextureData::load(path)?;
        self.upload_texture_data(key, &data)
    }

    pub fn upload_texture_data(
        &mut self,
        key: impl Into<String>,
        data: &TextureData,
    ) -> Result<(), String> {
        self.upload_texture_rgba8(&key.into(), data.width, data.height, &data.rgba8)
    }

    /// Upload decoded RGBA8 pixels. Existing keys are replaced atomically after
    /// the new GPU texture and bind group have been created successfully.
    pub fn upload_texture_rgba8(
        &mut self,
        key: &str,
        width: u32,
        height: u32,
        rgba8: &[u8],
    ) -> Result<(), String> {
        if key.trim().is_empty() {
            return Err("Texture key cannot be empty".to_owned());
        }
        if key == WHITE_TEXTURE_KEY {
            // The built-in white pixel is reserved for solid-color geometry.
            if width != 1 || height != 1 || rgba8 != [255, 255, 255, 255] {
                return Err("The built-in white texture key is reserved".to_owned());
            }
        }
        let data = TextureData::from_rgba8(width, height, rgba8.to_vec())?;
        let max_dimension = self.device.limits().max_texture_dimension_2d;
        if width > max_dimension || height > max_dimension {
            return Err(format!(
                "Texture dimensions {width}x{height} exceed the GPU limit {max_dimension}"
            ));
        }

        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(key),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &data.rgba8,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(key),
            layout: &self.texture_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });

        self.textures.insert(
            key.to_owned(),
            GpuTexture {
                _texture: texture,
                bind_group,
                width,
                height,
            },
        );
        Ok(())
    }

    pub fn texture_dimensions(&self, key: &str) -> Option<[u32; 2]> {
        self.textures
            .get(key)
            .map(|texture| [texture.width, texture.height])
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width == 0 || size.height == 0 {
            return;
        }
        self.size = size;
        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.device, &self.config);
    }

    pub fn render(&mut self, frame: &Frame) -> Result<(), String> {
        let surface_texture = match self.surface.get_current_texture() {
            Ok(texture) => texture,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            }
            Err(wgpu::SurfaceError::Timeout) => return Ok(()),
            Err(wgpu::SurfaceError::OutOfMemory) => {
                return Err("WGPU ran out of graphics memory".to_owned())
            }
            Err(wgpu::SurfaceError::Other) => {
                return Err("WGPU surface reported an unclassified presentation error".to_owned())
            }
        };

        let view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let batches = frame_batches(frame, [self.size.width as f32, self.size.height as f32]);

        let mut gpu_batches = Vec::with_capacity(batches.len());
        for batch in batches {
            let texture_key = batch
                .texture_key
                .unwrap_or_else(|| WHITE_TEXTURE_KEY.to_owned());
            if !self.textures.contains_key(&texture_key) {
                return Err(format!(
                    "Frame references texture '{texture_key}', but it has not been loaded"
                ));
            }
            let vertex_buffer = self
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("HTAH frame vertex batch"),
                    contents: cast_slice(&batch.vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                });
            gpu_batches.push((texture_key, vertex_buffer, batch.vertices.len() as u32));
        }

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("HTAH frame command encoder"),
            });

        {
            let color_attachments = [Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: frame.clear_color.r as f64,
                        g: frame.clear_color.g as f64,
                        b: frame.clear_color.b as f64,
                        a: frame.clear_color.a as f64,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })];

            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("HTAH textured 2D render pass"),
                color_attachments: &color_attachments,
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            for (texture_key, vertex_buffer, vertex_count) in &gpu_batches {
                let texture = self
                    .textures
                    .get(texture_key)
                    .expect("texture keys were validated before render pass");
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &texture.bind_group, &[]);
                pass.set_vertex_buffer(0, vertex_buffer.slice(..));
                pass.draw(0..*vertex_count, 0..1);
            }
        }

        self.queue.submit(Some(encoder.finish()));
        surface_texture.present();
        Ok(())
    }
}
