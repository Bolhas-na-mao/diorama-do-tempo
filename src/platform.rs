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
    use winit::{
        event_loop::{EventLoop, EventLoopProxy},
        window::{Window, WindowAttributes},
    };

    use crate::{App, Message, sun::Moment};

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
    pub fn run_app(event_loop: EventLoop<Message>, mut app: App) {
        event_loop
            .run_app(&mut app)
            .expect("o loop de eventos falhou");
    }

    /// No desktop não há controles na tela, só as teclas.
    pub fn connect_controls(_proxy: &EventLoopProxy<Message>) {}

    /// Sem página, a hora aparece no título da janela.
    pub fn show_moment(window: &Window, moment: &Moment) {
        window.set_title(&format!("Diorama do Tempo · {}", moment.clock()));
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::{JsCast, closure::Closure};
    use web_sys::{Element, HtmlInputElement};
    use winit::{
        event_loop::{EventLoop, EventLoopProxy},
        platform::web::{EventLoopExtWebSys, WindowAttributesExtWebSys},
        window::{Window, WindowAttributes},
    };

    use crate::{App, Message, sun::Moment};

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
    pub fn run_app(event_loop: EventLoop<Message>, app: App) {
        event_loop.spawn_app(app);
    }

    /// Procura um elemento da página pelo id, já com o tipo certo.
    fn element<T: JsCast>(id: &str) -> T {
        web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(id))
            .and_then(|element| element.dyn_into().ok())
            .unwrap_or_else(|| panic!("a página não tem o elemento #{id} esperado"))
    }

    /// Faz os controles da página mandarem mensagens ao loop de eventos.
    pub fn connect_controls(proxy: &EventLoopProxy<Message>) {
        let slider: HtmlInputElement = element("hour");
        let proxy = proxy.clone();
        let input = slider.clone();
        let on_input = Closure::<dyn FnMut()>::new(move || {
            let hour = input.value_as_number() as f32;
            let _ = proxy.send_event(Message::SetHour(hour));
        });
        slider
            .add_event_listener_with_callback("input", on_input.as_ref().unchecked_ref())
            .expect("não foi possível ouvir o seletor de hora");
        // O navegador vai chamar a função para sempre: ela não pode ser apagada no fim daqui.
        on_input.forget();
    }

    /// Mostra o momento atual nos controles.
    pub fn show_moment(_window: &Window, moment: &Moment) {
        element::<HtmlInputElement>("hour").set_value_as_number(moment.hour.into());
        element::<Element>("clock").set_text_content(Some(&moment.clock()));
    }
}
