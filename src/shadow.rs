use glam::{
    Mat4, Vec3,
    camera::rh::{proj::directx::orthographic, view::look_at_mat4},
};

use crate::{gpu::DEPTH_FORMAT, mesh::Mesh, vertex::Vertex};

/// Lado do mapa de sombra, em pixels. Maior deixa a borda da sombra mais nítida.
const MAP_SIZE: u32 = 2048;

/// Metade do lado da área coberta pelo mapa. Precisa caber a cena inteira.
const REACH: f32 = 8.0;

/// Distância da câmera do Sol até o centro da cena.
const DISTANCE: f32 = 15.0;

/// Matriz que leva um ponto do mundo para o mapa de sombra: a cena vista do Sol.
pub fn sun_view_projection(to_sun: Vec3) -> Mat4 {
    // Com o Sol a pino, Y não serve como "para cima": a câmera já olha nessa direção.
    let up = if to_sun.y.abs() > 0.99 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    let view = look_at_mat4(to_sun * DISTANCE, Vec3::ZERO, up);

    // Os raios do Sol são paralelos, então aqui não há perspectiva.
    let projection = orthographic(-REACH, REACH, -REACH, REACH, 0.0, DISTANCE * 2.0);

    projection * view
}

/// O mapa de sombra: a distância do Sol até a primeira coisa que cada raio atinge.
pub struct ShadowMap {
    pub view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
}

impl ShadowMap {
    pub fn new(
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        scene_buffer: &wgpu::Buffer,
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("mapa de sombra"),
            size: wgpu::Extent3d {
                width: MAP_SIZE,
                height: MAP_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            // Primeiro desenhamos nele; depois o shader da cena o lê.
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });

        // Em vez de devolver a distância guardada, compara com a que o shader informar.
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("mapa de sombra"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });

        let pipeline = create_pipeline(device, shader);

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("mapa de sombra"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: scene_buffer.as_entire_binding(),
            }],
        });

        Self {
            view: texture.create_view(&Default::default()),
            sampler,
            pipeline,
            bind_group,
        }
    }

    /// Desenha a cena vista do Sol, guardando só as distâncias.
    pub fn draw(&self, encoder: &mut wgpu::CommandEncoder, meshes: &[Mesh]) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("mapa de sombra"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        for mesh in meshes {
            mesh.draw(&mut pass);
        }
    }
}

fn create_pipeline(device: &wgpu::Device, shader: &wgpu::ShaderModule) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("mapa de sombra"),
        layout: None,
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_shadow"),
            compilation_options: Default::default(),
            buffers: &[Some(Vertex::LAYOUT)],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            // Afasta um pouco as distâncias, para uma superfície não sombrear a si mesma.
            bias: wgpu::DepthBiasState {
                constant: 2,
                slope_scale: 2.0,
                clamp: 0.0,
            },
        }),
        multisample: wgpu::MultisampleState::default(),
        // Sem fragment shader: só a distância interessa, não a cor.
        fragment: None,
        multiview_mask: None,
        cache: None,
    })
}
