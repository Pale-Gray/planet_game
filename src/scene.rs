use std::rc::Rc;

use crate::{
    input::InputState,
    planet_game::SharedState,
    rendering::{
        Context, Rendergraph,
        vulkan::{Image, Swapchain},
    },
    sdl,
};

pub struct SceneCreationState<'a> {
    pub context: &'a Rc<Context>,
    pub swapchain: &'a Swapchain,
    pub shared_state: &'a mut SharedState,
}

pub struct SceneTickUpdateState<'a> {
    pub shared_state: &'a mut SharedState,
    pub input_state: &'a InputState,
    pub window_size: (i32, i32),
    pub delta_time: f64,
}

pub struct SceneUpdateState<'a> {
    pub shared_state: &'a mut SharedState,
    pub input_state: &'a InputState,
    pub sdl_context: &'a sdl::Context,
    pub window: &'a sdl::Window,
    pub window_size: (i32, i32),
    pub delta_time: f64,
}

pub struct SceneRenderState<'a> {
    pub shared_state: &'a mut SharedState,
    pub rendergraph: &'a mut Rendergraph,
    pub swapchain_image: &'a mut Image,
    pub swapchain_depth_image: &'a mut Image,
    pub window: &'a sdl::Window,
    pub window_size: (i32, i32),
    pub delta_time: f64,
}

pub trait Scene {
    fn new(creation_state: SceneCreationState) -> Self
    where
        Self: Sized;
    fn tick_update(&mut self, tick_update_state: SceneTickUpdateState);
    fn update(&mut self, update_state: SceneUpdateState);
    fn render_frame(&mut self, render_state: SceneRenderState);
}

pub struct SceneState {
    current_scene: Option<Box<dyn Scene>>,
}

impl SceneState {
    pub fn new() -> Self {
        Self {
            current_scene: None,
        }
    }

    pub fn change_scene<S: Scene + 'static>(&mut self, creation_state: SceneCreationState) {
        self.current_scene = Some(Box::new(S::new(creation_state)));
    }

    pub fn tick_update_scene(&mut self, tick_update_state: SceneTickUpdateState) {
        if let Some(scene) = self.current_scene.as_mut() {
            scene.tick_update(tick_update_state);
        }
    }

    pub fn update_scene(&mut self, update_state: SceneUpdateState) {
        if let Some(scene) = self.current_scene.as_mut() {
            scene.update(update_state);
        }
    }

    pub fn render_scene_frame(&mut self, render_state: SceneRenderState) {
        if let Some(scene) = self.current_scene.as_mut() {
            scene.render_frame(render_state);
        }
    }
}
