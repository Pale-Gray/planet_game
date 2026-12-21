use std::{cell::RefCell, rc::Rc};

use ash::vk;
use glam::{Mat3, Mat4, Vec2, Vec3, camera};
use shaderc::ShaderKind;

use crate::{
    input::InputState,
    rendering::{
        Context, LinearRendergraph,
        vulkan::{
            Buffer, GraphicsPipeline, Image, ImageDescriptorSet, ImageView, ShaderModule, Swapchain,
        },
    },
    scene::{MainScene, SceneState},
    sdl::{self},
};

pub struct PlanetGame {
    swapchain: Rc<RefCell<Swapchain>>,
    scene_state: SceneState,
    input_state: Rc<RefCell<InputState>>,
    graphics_context: Rc<Context>,
    sdl_context: Rc<sdl::Context>,
    window: Rc<sdl::Window>,
}

const TICK_DELTA_TIME: f64 = 1.0 / 30.0;

// TODO: You need to ensure that the swapchain only has one owner
//       so you must keep the ownership of the swapchain here, and
//       only clone it per frame into the scene and for the rendergraph
//       or things GO TO SHIT!!
impl PlanetGame {
    pub fn new() -> Self {
        let sdl_context =
            sdl::Context::new(sdl::InitFlags::VIDEO).expect("failed to create SDL context");
        let primary_display = sdl_context.get_primary_display().unwrap();
        let sdl::Rect { x: _, y: _, w, h } = primary_display.rect().unwrap();

        let window = Rc::new(
            sdl_context
                .create_window(
                    "Planet Game",
                    w / 2,
                    h / 2,
                    sdl::WindowFlags::RESIZABLE | sdl::WindowFlags::VULKAN,
                )
                .expect("failed to create SDL window"),
        );
        let graphics_context = Context::from_window(&window).unwrap();
        let swapchain = Swapchain::new(graphics_context.clone()).unwrap();
        let input_state = Rc::new(RefCell::new(InputState::new(
            sdl_context.clone(),
            window.clone(),
        )));

        let mut scene_state = SceneState::new(
            graphics_context.clone(),
            sdl_context.clone(),
            swapchain.clone(),
            input_state.clone(),
            window.clone(),
        );

        scene_state.change_scene::<MainScene>();

        window.set_visible(true).unwrap();

        Self {
            input_state,
            sdl_context,
            window,
            graphics_context,
            swapchain,
            scene_state,
        }
    }

    pub fn run(&mut self) {
        let mut running = true;
        let mut previous = self.sdl_context.get_ticks();
        let mut delta_time = 0.0;
        let mut elapsed_time = 0.0;

        while running {
            elapsed_time += delta_time;

            let current = self.sdl_context.get_ticks();
            delta_time = (current - previous) as f64 / 1000.0;
            previous = current;

            self.input_state.borrow_mut().poll();

            for event in self.sdl_context.events() {
                match event {
                    sdl::Event::Window {
                        event_type: sdl::EventType::WINDOW_RESIZED,
                        timestamp: _,
                        window_id: _,
                        data_1,
                        data_2,
                    } => {
                        println!("resize");

                        if data_1 > 0 && data_2 > 0 {
                            self.scene_state.recreate_rendergraph();

                            self.swapchain
                                .borrow_mut()
                                .resize(data_1 as u32, data_2 as u32);
                        }
                    }
                    sdl::Event::Quit {
                        event_type: _,
                        timestamp: _,
                    } => {
                        println!("quitting game");
                        running = false;
                    }
                    sdl::Event::Keyboard {
                        event_type: _,
                        timestamp: _,
                        window_id: _,
                        which: _,
                        scancode: _,
                        key,
                        modifiers: _,
                        raw: _,
                        down,
                        repeat: false,
                    } => {
                        self.input_state.borrow_mut().update_key_state(key, down);
                    }
                    sdl::Event::MouseButton {
                        event_type: _,
                        timestamp: _,
                        window_id: _,
                        which: _,
                        button,
                        down,
                        clicks: _,
                        x: _,
                        y: _,
                    } => {
                        self.input_state
                            .borrow_mut()
                            .update_mouse_button_state(button.into(), down);
                    }
                    sdl::Event::MouseMotion {
                        event_type: _,
                        timestamp: _,
                        window_id: _,
                        which: _,
                        state: _,
                        x,
                        y,
                        xrel,
                        yrel,
                    } => {
                        self.input_state
                            .borrow_mut()
                            .update_mouse_motion(Vec2::new(x, y), Vec2::new(xrel, yrel));
                    }
                    sdl::Event::TouchFinger {
                        event_type: _,
                        timestamp: _,
                        touch_id: _,
                        finger_id: _,
                        x: _,
                        y: _,
                        dx: _,
                        dy: _,
                        pressure: _,
                        window_id: _,
                    } => {
                        println!("e");
                    }
                    sdl::Event::MouseWheel {
                        event_type: _,
                        timestamp: _,
                        window_id: _,
                        which: _,
                        x,
                        y,
                        direction: _,
                        mouse_x: _,
                        mouse_y: _,
                        integer_x: _,
                        integer_y: _,
                    } => {
                        self.input_state
                            .borrow_mut()
                            .update_mouse_scroll(Vec2::new(x, y));
                    }
                    _ => (),
                }
            }

            if elapsed_time >= TICK_DELTA_TIME {
                elapsed_time -= TICK_DELTA_TIME;

                self.scene_state.tick_update(delta_time, TICK_DELTA_TIME);
            }

            if !self.scene_state.should_render_frame() {
                let (width, height) = self.window.pixel_size().unwrap();
                self.swapchain
                    .borrow_mut()
                    .resize(width as u32, height as u32);

                self.scene_state.update(delta_time, TICK_DELTA_TIME);
            } else {
                self.scene_state.update(delta_time, TICK_DELTA_TIME);
            }
        }
    }
}
