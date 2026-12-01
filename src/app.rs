use std::io::Write;

use portable_pty::{Child, MasterPty};
use winit::{
    application::ApplicationHandler,
    event::{KeyEvent, WindowEvent},
    keyboard::{Key, NamedKey},
    window::Window,
};

pub struct App {
    window: Option<Window>,
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
}

impl App {
    pub fn new(
        master: Box<dyn MasterPty + Send>,
        writer: Box<dyn Write + Send>,
        child: Box<dyn Child + Send + Sync>,
    ) -> Self {
        Self {
            window: None,
            master,
            writer,
            child,
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        if self.window.is_none() {
            let window = Window::default_attributes()
                .with_title("MyTerm")
                .with_inner_size(winit::dpi::LogicalSize::new(1000, 1000));
            self.window = Some(event_loop.create_window(window).unwrap());
        }
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::KeyboardInput {
                device_id,
                event,
                is_synthetic: _,
            } => {
                if event.state == winit::event::ElementState::Pressed {
                    match event.logical_key {
                        Key::Named(val) => match val {
                            NamedKey::Enter => {
                                _ = self.writer.write_all(b"\r");
                            }
                            NamedKey::Backspace => {
                                _ = self.writer.write_all(b"\x7f");
                            }
                            NamedKey::Tab => {
                                _ = self.writer.write_all(b"\t");
                            }
                            NamedKey::Escape => {
                                _ = self.writer.write_all(b"\x1b");
                            }
                            NamedKey::Space => {
                                _ = self.writer.write_all(b" ");
                            }
                            _ => {}
                        },
                        Key::Character(val) => {
                            _ = self.writer.write_all(val.as_bytes());
                        }
                        _ => {}
                    }
                    _ = self.writer.flush();
                }
            }

            _ => (),
        }
    }
}
