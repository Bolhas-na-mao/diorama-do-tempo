use std::sync::Arc;

use wgpu::CurrentSurfaceTexture;
use winit::{dpi::PhysicalSize, window::Window};

/// Azul do Bolhas (#C4EFFF) em valores lineares, que é como a GPU calcula cor.
const BACKGROUND: wgpu::Color = wgpu::Color {
    r: 0.552,
    g: 0.863,
    b: 1.0,
    a: 1.0,
};

/// Tudo o que é preciso para desenhar numa janela.
pub struct Gpu {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl Gpu {
    pub async fn new(window: Arc<Window>) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());

        // Surface: a área da janela onde a GPU pode desenhar.
        let surface = instance
            .create_surface(window.clone())
            .expect("não foi possível desenhar nesta janela");

        // Adapter: a placa de vídeo física.
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .expect("nenhuma GPU compatível encontrada");

        let info = adapter.get_info();
        println!("GPU: {} ({:?})", info.name, info.backend);

        // Device cria recursos na GPU; Queue envia trabalho para ela.
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .expect("a GPU recusou a conexão");

        let size = window.inner_size();
        let config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("a GPU não suporta esta janela");
        surface.configure(&device, &config);
        window.request_redraw();

        Self {
            window,
            surface,
            config,
            device,
            queue,
        }
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        // Uma janela minimizada pode ter tamanho zero, que a GPU não aceita.
        if size.width == 0 || size.height == 0 {
            return;
        }
        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.device, &self.config);
        self.window.request_redraw();
    }

    pub fn render(&mut self) {
        // Pega a próxima imagem em que podemos desenhar.
        let frame = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(frame) | CurrentSurfaceTexture::Suboptimal(frame) => {
                frame
            }
            CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                self.window.request_redraw();
                return;
            }
            CurrentSurfaceTexture::Timeout => {
                self.window.request_redraw();
                return;
            }
            CurrentSurfaceTexture::Occluded => return,
            CurrentSurfaceTexture::Lost | CurrentSurfaceTexture::Validation => {
                eprintln!("não foi possível obter a imagem da janela");
                return;
            }
        };
        let view = frame.texture.create_view(&Default::default());

        // O encoder anota os comandos; nada é executado ainda.
        let mut encoder = self.device.create_command_encoder(&Default::default());

        // Por enquanto, o único comando é limpar a tela com uma cor.
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("fundo"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(BACKGROUND),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });

        // Agora sim: envia os comandos e mostra o resultado na janela.
        self.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        self.queue.present(frame);
    }
}
