mod camera;
mod cube;
mod gpu;
mod vertex;

use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

use gpu::Gpu;

/// O aplicativo começa sem janela: o sistema avisa quando ela pode ser criada.
#[derive(Default)]
struct App {
    gpu: Option<Gpu>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }

        let attributes = Window::default_attributes().with_title("Diorama do Tempo");
        let window = event_loop
            .create_window(attributes)
            .expect("não foi possível criar a janela");

        // A conversa com a GPU é assíncrona; o pollster espera ela terminar.
        self.gpu = Some(pollster::block_on(Gpu::new(Arc::new(window))));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(gpu) = &mut self.gpu else { return };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => gpu.resize(size),
            WindowEvent::RedrawRequested => gpu.render(),
            _ => {}
        }
    }
}

fn main() {
    env_logger::init();

    let event_loop = EventLoop::new().expect("não foi possível iniciar o loop de eventos");
    event_loop
        .run_app(&mut App::default())
        .expect("o loop de eventos falhou");
}
