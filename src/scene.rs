use std::rc::Rc;

use glam::{IVec2, Vec2};

use crate::{
    input::InputState,
    rendering::{
        Context, Rendergraph,
        vulkan::{Fence, Image, Semaphore},
    },
};

pub trait Scene {
    fn new(context: &Rc<Context>) -> Self
    where
        Self: Sized;
    fn tick_update(&mut self, input_state: &InputState, window_size: IVec2, delta_time: f64);
    fn update(&mut self, input_state: &InputState, window_size: IVec2, delta_time: f64);
    fn render_frame(
        &mut self,
        rendergraph: &mut Rendergraph,
        swapchain_fence: &Fence,
        swapchain_image_acquired_semaphore: &Semaphore,
        swapchain_render_complete_semaphore: &Semaphore,
        swapchain_image: &Image,
        swapchain_depth_image: &Image,
        window_size: IVec2,
        delta_time: f64,
    );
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

    pub fn change_scene<S: Scene + 'static>(&mut self, context: &Rc<Context>) {
        self.current_scene = Some(Box::new(S::new(context)));
    }

    pub fn tick_update_scene(
        &mut self,
        input_state: &InputState,
        window_size: IVec2,
        delta_time: f64,
    ) {
        if let Some(scene) = self.current_scene.as_mut() {
            scene.tick_update(input_state, window_size, delta_time);
        }
    }

    pub fn update_scene(&mut self, input_state: &InputState, window_size: IVec2, delta_time: f64) {
        if let Some(scene) = self.current_scene.as_mut() {
            scene.update(input_state, window_size, delta_time);
        }
    }

    pub fn render_scene_frame(
        &mut self,
        rendergraph: &mut Rendergraph,
        swapchain_fence: &Fence,
        swapchain_image_acquired_semaphore: &Semaphore,
        swapchain_render_complete_semaphore: &Semaphore,
        swapchain_image: &Image,
        swapchain_depth_image: &Image,
        window_size: IVec2,
        delta_time: f64,
    ) {
        if let Some(scene) = self.current_scene.as_mut() {
            scene.render_frame(
                rendergraph,
                swapchain_fence,
                swapchain_image_acquired_semaphore,
                swapchain_render_complete_semaphore,
                swapchain_image,
                swapchain_depth_image,
                window_size,
                delta_time,
            );
        }
    }
}
