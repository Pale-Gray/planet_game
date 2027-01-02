mod compression;
mod core;
mod positioning;
mod scenes;

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use ash::vk;
use glam::Vec2;

use crate::{
    input::InputState,
    planet_game::{core::Block, scenes::MainScene},
    rendering::{
        Context, Rendergraph,
        vulkan::{Fence, Semaphore, Swapchain},
    },
    scene::{
        SceneCreationState, SceneRenderState, SceneState, SceneTickUpdateState, SceneUpdateState,
    },
    sdl::{self},
};

pub struct SharedState {
    pub blocks: HashMap<&'static str, Block>,
}

impl SharedState {
    pub fn new() -> Self {
        Self {
            blocks: HashMap::new(),
        }
    }
}

pub struct PlanetGame {
    window: sdl::Window,
    input_state: InputState,
    scene_state: SceneState,
    fence: Fence,
    image_acquired_semaphore: Semaphore,
    render_complete_semaphores: Vec<Semaphore>,
    swapchain: Swapchain,
    is_swapchain_okay: Rc<RefCell<bool>>,
    rendergraph: Rendergraph,
    sdl_context: sdl::Context,
    graphics_context: Rc<Context>,
    shared_state: SharedState,
}

const TICK_DELTA_TIME: f64 = 1.0 / 30.0;

impl PlanetGame {
    pub fn new() -> Self {
        let sdl_context =
            sdl::Context::new(sdl::InitFlags::VIDEO).expect("failed to create SDL context");
        let primary_display = sdl_context.get_primary_display().unwrap();
        let sdl::Rect { x: _, y: _, w, h } = primary_display.rect().unwrap();

        let window = sdl_context
            .create_window(
                "Planet Game",
                w / 2,
                h / 2,
                sdl::WindowFlags::RESIZABLE | sdl::WindowFlags::VULKAN,
            )
            .expect("failed to create SDL window");
        let graphics_context = Context::from_window(&window).unwrap();
        let swapchain = Swapchain::new(graphics_context.clone()).unwrap();
        let input_state = InputState::new();
        let mut shared_state = SharedState::new();
        let mut scene_state = SceneState::new();
        scene_state.change_scene::<MainScene>(SceneCreationState {
            shared_state: &mut shared_state,
            context: &graphics_context,
            swapchain: &swapchain,
        });
        let rendergraph = Rendergraph::new(graphics_context.clone());
        let fence = Fence::new(graphics_context.clone(), true).unwrap();
        let image_acquired_semaphore = Semaphore::new(graphics_context.clone()).unwrap();
        let render_complete_semaphores = (0..swapchain.image_count())
            .map(|_| Semaphore::new(graphics_context.clone()).unwrap())
            .collect();

        window.set_visible(true).unwrap();

        Self {
            swapchain,
            is_swapchain_okay: Rc::new(RefCell::new(true)),
            input_state,
            scene_state,
            graphics_context,
            sdl_context,
            window,
            rendergraph,
            fence,
            image_acquired_semaphore,
            render_complete_semaphores,
            shared_state,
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

            self.input_state.poll();

            for event in self.sdl_context.events(self.is_swapchain_okay.clone()) {
                match event {
                    sdl::Event::Window {
                        event_type: sdl::EventType::WINDOW_RESIZED,
                        timestamp: _,
                        window_id: _,
                        data_1,
                        data_2,
                    } => {
                        self.swapchain.resize(data_1 as u32, data_2 as u32);
                        self.render_complete_semaphores = (0..self.swapchain.image_count())
                            .map(|_| Semaphore::new(self.graphics_context.clone()).unwrap())
                            .collect();

                        *self.is_swapchain_okay.borrow_mut() = true;

                        self.render_loop(delta_time);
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
                        self.input_state.update_key_state(key, down);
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
                            .update_mouse_motion(Vec2::new(x, y), Vec2::new(xrel, yrel));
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
                        self.input_state.update_mouse_scroll(Vec2::new(x, y));
                    }
                    _ => (),
                }
            }

            if elapsed_time >= TICK_DELTA_TIME {
                elapsed_time -= TICK_DELTA_TIME;

                // call tick update on scene
                self.scene_state.tick_update_scene(SceneTickUpdateState {
                    shared_state: &mut self.shared_state,
                    input_state: &self.input_state,
                    window_size: self.window.pixel_size().unwrap(),
                    delta_time: TICK_DELTA_TIME,
                });
            }

            // call update on scene
            self.scene_state.update_scene(SceneUpdateState {
                shared_state: &mut self.shared_state,
                input_state: &self.input_state,
                sdl_context: &self.sdl_context,
                window: &self.window,
                window_size: self.window.pixel_size().unwrap(),
                delta_time,
            });

            // render a frame
            self.render_loop(delta_time);
        }

        unsafe {
            self.graphics_context.device().device_wait_idle().unwrap();
        }
    }

    fn render_loop(&mut self, delta_time: f64) {
        if *self.is_swapchain_okay.borrow() {
            self.fence.wait().unwrap();
            self.fence.reset().unwrap();

            match self
                .swapchain
                .acquire_next_image(Some(&self.image_acquired_semaphore))
            {
                Ok((swapchain_depth_image, swapchain_image, image_index)) => {
                    self.rendergraph.start();

                    self.scene_state.render_scene_frame(SceneRenderState {
                        shared_state: &mut self.shared_state,
                        rendergraph: &mut self.rendergraph,
                        swapchain_image,
                        swapchain_depth_image,
                        window: &self.window,
                        window_size: self.window.pixel_size().unwrap(),
                        delta_time,
                    });

                    swapchain_image.transfer_layout(
                        self.rendergraph.command_buffer(),
                        vk::ImageLayout::GENERAL,
                        vk::ImageLayout::PRESENT_SRC_KHR,
                    );

                    self.rendergraph.end(
                        &self.image_acquired_semaphore,
                        self.render_complete_semaphores
                            .get(image_index as usize)
                            .unwrap(),
                        &self.fence,
                    );

                    match self.swapchain.present(
                        image_index,
                        vec![
                            self.render_complete_semaphores
                                .get(image_index as usize)
                                .unwrap(),
                        ],
                    ) {
                        Err(vk::Result::ERROR_OUT_OF_DATE_KHR)
                        | Err(vk::Result::SUBOPTIMAL_KHR) => {
                            *self.is_swapchain_okay.borrow_mut() = false;
                        }
                        Err(err) => panic!("panicked with error {err}"),
                        _ => (),
                    }
                }
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) | Err(vk::Result::SUBOPTIMAL_KHR) => {
                    *self.is_swapchain_okay.borrow_mut() = false;
                }
                Err(err) => panic!("panicked with error {err}"),
            }
        }
    }
}
