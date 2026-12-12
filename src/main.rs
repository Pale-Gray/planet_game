mod planet_app;
mod rendering;
mod sdl;

use std::ffi::CStr;

use sdl3_sys::{error::SDL_GetError, events::{SDL_Event, SDL_EventType, SDL_PollEvent}, init::{SDL_Init, SDL_InitFlags, SDL_Quit}, video::{SDL_CreateWindow, SDL_DestroyWindow, SDL_WindowFlags}};
use winit::event_loop::{EventLoop, ControlFlow};
use planet_app::PlanetApp;

fn main() {
    unsafe {
        // if !SDL_Init(SDL_InitFlags::VIDEO) {
        //     panic!("Failed to initialize SDL:\n{}", CStr::from_ptr(SDL_GetError()).to_str().unwrap());
        // }
        // println!("Initialized SDL");
        // 
        // let window = SDL_CreateWindow(c"hello".as_ptr(), 1200, 800, SDL_WindowFlags::RESIZABLE);
        // if window.is_null() {
        //     panic!("Failed to create SDL window:\n{}", CStr::from_ptr(SDL_GetError()).to_str().unwrap());
        // }
        // println!("Created SDL Window");
        // 
        // let mut running = true;
        // while running {
        //     let mut event = SDL_Event::default();
        //     while SDL_PollEvent(std::ptr::from_mut(&mut event)) {
        //         println!("Got event {}", event.r#type);
        //         
        //         if event.event_type() == SDL_EventType::WINDOW_CLOSE_REQUESTED {
        //             running = false;
        //         }
        //     }
        // }
        // 
        // SDL_Quit();
        
        let sdl_context = sdl::Context::new(sdl::InitFlags::VIDEO).expect("failed to create sdl context");
        
        let _window = sdl_context.create_window("SDL Window", 1200, 800, sdl::WindowFlags::RESIZABLE).expect("failed to create sdl window");
        
        let mut running = true;
        while running {
            for event in sdl_context.events() {
                if let sdl::Event::Window { event_type: sdl::EventType::WINDOW_CLOSE_REQUESTED, timestamp: _, window_id: _, data_1: _, data_2: _ } = event {
                    running = false;
                }
            }
        }
    }
    
    // let event_loop = EventLoop::new().unwrap();
    // event_loop.set_control_flow(ControlFlow::Poll);
    // 
    // let mut app = PlanetApp::new();
    // event_loop.run_app(&mut app).unwrap();
}
