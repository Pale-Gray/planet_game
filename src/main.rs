mod planet_app;
mod rendering;

use winit::event_loop::{EventLoop, ControlFlow};
use planet_app::PlanetApp;

fn main() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = PlanetApp::new();
    event_loop.run_app(&mut app).unwrap();
}
