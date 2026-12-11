//! O que muda entre o desktop e o navegador. O resto do código é igual nos dois.

use winit::window::{Window, WindowAttributes};

#[cfg(not(target_arch = "wasm32"))]
pub use desktop::*;
#[cfg(target_arch = "wasm32")]
pub use web::*;

fn base_attributes() -> WindowAttributes {
    Window::default_attributes().with_title("Diorama do Tempo")
}

#[cfg(not(target_arch = "wasm32"))]
mod desktop {
    use winit::{event_loop::EventLoop, window::WindowAttributes};

    use crate::{App, gpu::Gpu};

    pub fn init_logging() {
        env_logger::init();
    }

    pub fn window_attributes() -> WindowAttributes {
        super::base_attributes()
    }

    /// Espera a tarefa terminar.
    pub fn run_async(task: impl Future<Output = ()> + 'static) {
        pollster::block_on(task);
    }

    /// Só volta quando a janela fecha.
    pub fn run_app(event_loop: EventLoop<Gpu>, mut app: App) {
        event_loop
            .run_app(&mut app)
            .expect("o loop de eventos falhou");
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use winit::{
        event_loop::EventLoop,
        platform::web::{EventLoopExtWebSys, WindowAttributesExtWebSys},
        window::WindowAttributes,
    };

    use crate::{App, gpu::Gpu};

    /// Mostra os erros do Rust no console do navegador.
    pub fn init_logging() {
        console_error_panic_hook::set_once();
    }

    /// A "janela" é um canvas, acrescentado ao fim da página.
    pub fn window_attributes() -> WindowAttributes {
        super::base_attributes().with_append(true)
    }

    /// Entrega a tarefa ao navegador, que a executa aos poucos.
    pub fn run_async(task: impl Future<Output = ()> + 'static) {
        wasm_bindgen_futures::spawn_local(task);
    }

    /// Entrega o loop ao navegador e volta na hora.
    pub fn run_app(event_loop: EventLoop<Gpu>, app: App) {
        event_loop.spawn_app(app);
    }
}
