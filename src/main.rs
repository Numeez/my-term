use crate::app::App;
use portable_pty::{CommandBuilder, native_pty_system};
use std::io::Read;
use winit::event_loop::{ControlFlow, EventLoop};

mod app;

fn main() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);
    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(portable_pty::PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();
    let mut cmd = CommandBuilder::new_default_prog();
    cmd.env("TERM", "xterm-256color");
    let child = pair.slave.spawn_command(cmd).unwrap();
    drop(pair.slave);
    let mut reader = pair.master.try_clone_reader().unwrap();
    std::thread::spawn(move || {
        let mut buffer = [0u8; 4096];
        loop {
            match reader.read(&mut buffer) {
                Ok(n) => {
                    if n == 0 {
                        break;
                    }
                    eprintln!("{:?}", String::from_utf8_lossy(&buffer[0..n]))
                }
                Err(e) => {
                    eprintln!("error occured: {:?}", e);
                    break;
                }
            }
        }
    });
    let writer = pair.master.take_writer().unwrap();
    let mut app = App::new(pair.master, writer, child);
    event_loop.run_app(&mut app).unwrap();
}
