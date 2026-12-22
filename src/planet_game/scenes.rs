use ash::vk;
use glam::IVec2;

use crate::scene::Scene;

pub struct MainScene {}

impl Scene for MainScene {
    fn new(context: &std::rc::Rc<crate::rendering::Context>) -> Self
    where
        Self: Sized,
    {
        Self {}
    }

    fn tick_update(
        &mut self,
        input_state: &crate::input::InputState,
        window_size: IVec2,
        delta_time: f64,
    ) {
    }

    fn update(
        &mut self,
        input_state: &crate::input::InputState,
        window_size: IVec2,
        delta_time: f64,
    ) {
    }

    fn render_frame(
        &mut self,
        rendergraph: &mut crate::rendering::Rendergraph,
        swapchain_fence: &crate::rendering::vulkan::Fence,
        swapchain_image_acquired_semaphore: &crate::rendering::vulkan::Semaphore,
        swapchain_render_complete_semaphore: &crate::rendering::vulkan::Semaphore,
        swapchain_image: &crate::rendering::vulkan::Image,
        swapchain_depth_image: &crate::rendering::vulkan::Image,
        window_size: IVec2,
        delta_time: f64,
    ) {
        rendergraph
            .start()
            .with_pass(vec![swapchain_image], swapchain_depth_image, |pass| {
                pass.set_scissor(window_size.x as f32, window_size.y as f32)
                    .set_viewport(window_size.x as f32, window_size.y as f32, 0.0, 1.0)
                    .clear_color_attachment(0, 1.0, 0.0, 0.0, 1.0);
            })
            .end(
                swapchain_image_acquired_semaphore,
                swapchain_render_complete_semaphore,
                swapchain_fence,
            );
    }
}
