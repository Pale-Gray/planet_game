use std::{ptr::without_provenance, sync::Arc};

use ash::{khr, vk};
use winit::{application::ApplicationHandler, dpi::{PhysicalPosition, PhysicalSize}, event::WindowEvent, event_loop::ActiveEventLoop, raw_window_handle::HasDisplayHandle, window::{Window, WindowId}};

use crate::rendering::{Context, vulkan::{Fence, Semaphore, Swapchain}};
pub struct PlanetApp {
    window: Option<Arc<Window>>,
    context: Option<Arc<Context>>,
    swapchain: Option<Arc<Swapchain>>,
}

impl Default for PlanetApp {
    fn default() -> Self {
        Self::new()
    }
}

impl PlanetApp {
    pub fn new() -> Self {
        Self {
            window: None,
            context: None,
            swapchain: None,
        }
    }
}

impl ApplicationHandler for PlanetApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() { return; }
        
        let primary_monitor = event_loop.available_monitors().next().unwrap();
        let window_size = PhysicalSize::new(primary_monitor.size().width / 2, primary_monitor.size().height / 2);
        let window_position = PhysicalPosition::new(primary_monitor.position().x + (window_size.width / 2) as i32, primary_monitor.position().y + (window_size.height / 2) as i32);

        let window_attributes = Window::default_attributes()
            .with_visible(false)
            .with_resizable(true)
            .with_inner_size(window_size)
            .with_position(window_position)
            .with_title("Planet");
        
        self.window = Some(Arc::new(event_loop.create_window(window_attributes).unwrap()));
        let window = self.window.as_ref().unwrap();
        
        self.context = Some(Context::from_window(window.clone()).unwrap());
        let context = self.context.as_ref().unwrap();
        
        self.swapchain = Some(Swapchain::new(context.clone()).unwrap());
        
        for idx in 0..25 {
            let fence = Fence::new(context.clone(), false).unwrap();
            let semaphore = Semaphore::new(context.clone()).unwrap();
        }
        
        window.set_visible(true);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent)
    {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            },
            WindowEvent::RedrawRequested => {
                if event_loop.exiting() { return; }
            },
            WindowEvent::KeyboardInput { device_id: _, event, is_synthetic: _ } => {
                println!("{:?} was {:?}", event.physical_key, event.state);
            },
            _ => {}
        }
    }
}
