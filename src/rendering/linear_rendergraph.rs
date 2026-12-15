use std::{cell::RefCell, sync::Arc};

use ash::{khr, vk};

use crate::rendering::{
    Context,
    vulkan::{
        AttachmentKind, CommandBuffer, Fence, GraphicsPipeline, Image, ImageDescriptorSet,
        ImageView, Semaphore, Swapchain,
    },
};

#[derive(Clone)]
pub struct LinearRendergraph {
    context: Arc<Context>,
    swapchain: Arc<Swapchain>,
    fence: Arc<Fence>,
    image_acquired_semaphore: Arc<Semaphore>,
    render_complete_semaphores: Vec<Arc<Semaphore>>,
    command_buffer: Arc<CommandBuffer>,
    acquired_image_index: usize,
}

impl Drop for LinearRendergraph {
    fn drop(&mut self) {
        unsafe {
            self.context.device().device_wait_idle().unwrap();
        }
    }
}

impl LinearRendergraph {
    pub fn new(context: Arc<Context>, swapchain: Arc<Swapchain>) -> Self {
        let fence = Fence::new(context.clone(), true).unwrap();
        let image_acquired_semaphore = Semaphore::new(context.clone()).unwrap();
        let render_complete_semaphores = (0..swapchain.image_count())
            .map(|_| Semaphore::new(context.clone()).unwrap())
            .collect();
        let command_buffer = CommandBuffer::new(context.clone()).unwrap();

        Self {
            context,
            swapchain,
            fence,
            image_acquired_semaphore,
            render_complete_semaphores,
            command_buffer,
            acquired_image_index: 0,
        }
    }

    pub fn start(&mut self) -> &mut Self {
        self.fence.wait().unwrap();
        self.fence.reset().unwrap();

        unsafe {
            let swapchain_device =
                khr::swapchain::Device::new(self.context.instance(), self.context.device());

            self.acquired_image_index = swapchain_device
                .acquire_next_image(
                    *self.swapchain.handle(),
                    u64::MAX,
                    *self.image_acquired_semaphore.handle(),
                    vk::Fence::null(),
                )
                .unwrap()
                .0 as usize;

            let command_buffer_begin_info = vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);

            self.context
                .device()
                .begin_command_buffer(*self.command_buffer.handle(), &command_buffer_begin_info)
                .unwrap();

            let image_memory_barriers = [
                general_image_memory_barrier(
                    self.swapchain.image(self.acquired_image_index).unwrap(),
                    self.swapchain
                        .image_view(self.acquired_image_index)
                        .unwrap(),
                    vk::ImageLayout::UNDEFINED,
                    vk::ImageLayout::GENERAL,
                ),
                general_image_memory_barrier(
                    self.swapchain.depth_image(),
                    self.swapchain.depth_image_view(),
                    vk::ImageLayout::UNDEFINED,
                    vk::ImageLayout::GENERAL,
                ),
            ];

            let dependency_info =
                vk::DependencyInfo::default().image_memory_barriers(&image_memory_barriers);

            self.context
                .device()
                .cmd_pipeline_barrier2(*self.command_buffer.handle(), &dependency_info);
        }

        self
    }

    pub fn end(&mut self) -> &mut Self {
        unsafe {
            let image_memory_barriers = [general_image_memory_barrier(
                self.swapchain.image(self.acquired_image_index).unwrap(),
                self.swapchain
                    .image_view(self.acquired_image_index)
                    .unwrap(),
                vk::ImageLayout::GENERAL,
                vk::ImageLayout::PRESENT_SRC_KHR,
            )];

            let dependency_info =
                vk::DependencyInfo::default().image_memory_barriers(&image_memory_barriers);

            self.context
                .device()
                .cmd_pipeline_barrier2(*self.command_buffer.handle(), &dependency_info);

            self.context
                .device()
                .end_command_buffer(*self.command_buffer.handle())
                .unwrap();

            let wait_semaphore_infos = [vk::SemaphoreSubmitInfo::default()
                .semaphore(*self.image_acquired_semaphore.handle())
                .stage_mask(vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)];

            let submit_infos = [vk::CommandBufferSubmitInfo::default()
                .command_buffer(*self.command_buffer.handle())];

            let signal_semaphore_infos = [vk::SemaphoreSubmitInfo::default()
                .semaphore(
                    *self
                        .render_complete_semaphores
                        .get(self.acquired_image_index)
                        .unwrap()
                        .handle(),
                )
                .stage_mask(vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)];

            let submit_info = vk::SubmitInfo2::default()
                .wait_semaphore_infos(&wait_semaphore_infos)
                .command_buffer_infos(&submit_infos)
                .signal_semaphore_infos(&signal_semaphore_infos);

            self.context
                .device()
                .queue_submit2(
                    *self.context.graphics_queue().handle(),
                    &[submit_info],
                    *self.fence.handle(),
                )
                .unwrap();
        }

        self
    }

    pub fn present(&mut self) -> &mut Self {
        unsafe {
            let wait_semaphores = [*self
                .render_complete_semaphores
                .get(self.acquired_image_index)
                .unwrap()
                .handle()];

            let swapchains = [*self.swapchain.handle()];

            let image_indices = [self.acquired_image_index as u32];

            let present_info = vk::PresentInfoKHR::default()
                .wait_semaphores(&wait_semaphores)
                .swapchains(&swapchains)
                .image_indices(&image_indices);

            let swapchain_device =
                khr::swapchain::Device::new(self.context.instance(), self.context.device());
            swapchain_device
                .queue_present(*self.context.graphics_queue().handle(), &present_info)
                .unwrap();
        }

        self
    }

    /// begins a pass that renders to attachments
    pub fn with_pass(
        &mut self,
        attachments: Option<Vec<&Arc<ImageView>>>,
        pass: impl FnOnce(&mut RendergraphPass),
    ) -> &mut Self {
        let mut color_attachments = Vec::new();

        color_attachments.push(
            vk::RenderingAttachmentInfo::default()
                .image_view(
                    *self
                        .swapchain
                        .image_view(self.acquired_image_index)
                        .unwrap()
                        .handle(),
                )
                .image_layout(vk::ImageLayout::GENERAL)
                .load_op(vk::AttachmentLoadOp::LOAD)
                .store_op(vk::AttachmentStoreOp::STORE),
        );

        let depth_attachment = vk::RenderingAttachmentInfo::default()
            .image_view(*self.swapchain.depth_image_view().handle())
            .image_layout(vk::ImageLayout::GENERAL)
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(vk::AttachmentStoreOp::STORE);

        if let Some(image_views) = attachments {
            color_attachments.clear();

            for view in image_views {
                color_attachments.push(
                    vk::RenderingAttachmentInfo::default()
                        .image_view(*view.handle())
                        .image_layout(vk::ImageLayout::GENERAL)
                        .load_op(vk::AttachmentLoadOp::LOAD)
                        .store_op(vk::AttachmentStoreOp::STORE),
                );
            }
        }

        let (window_width, window_height) = self.context.window().pixel_size().unwrap();

        let rendering_info = vk::RenderingInfo::default()
            .render_area(
                vk::Rect2D::default().extent(
                    vk::Extent2D::default()
                        .width(window_width as u32)
                        .height(window_height as u32),
                ),
            )
            .layer_count(1)
            .color_attachments(&color_attachments)
            .depth_attachment(&depth_attachment);

        unsafe {
            self.context
                .device()
                .cmd_begin_rendering(*self.command_buffer.handle(), &rendering_info);
        }

        pass(&mut RendergraphPass::new(
            self.context.clone(),
            self.swapchain.clone(),
            self.command_buffer.clone(),
        ));

        unsafe {
            self.context
                .device()
                .cmd_end_rendering(*self.command_buffer.handle());
        }
        self
    }
}

// =-------------------------=
// | rendergraph_pass struct |
// =-------------------------=

pub struct RendergraphPass {
    context: Arc<Context>,
    swapchain: Arc<Swapchain>,
    command_buffer: Arc<CommandBuffer>,
    current_viewport: vk::Viewport,
    current_graphics_pipeline: Option<Arc<GraphicsPipeline>>,
}

impl RendergraphPass {
    pub fn new(
        context: Arc<Context>,
        swapchain: Arc<Swapchain>,
        command_buffer: Arc<CommandBuffer>,
    ) -> Self {
        Self {
            context,
            swapchain,
            command_buffer,
            current_viewport: vk::Viewport::default(),
            current_graphics_pipeline: None,
        }
    }

    pub fn clear_color_attachment(
        &mut self,
        attachment_index: u32,
        r: f32,
        g: f32,
        b: f32,
        a: f32,
    ) -> &mut Self {
        let clear_attachments = [vk::ClearAttachment::default()
            .aspect_mask(vk::ImageAspectFlags::COLOR)
            .color_attachment(attachment_index)
            .clear_value({
                let mut clear_value = vk::ClearValue::default();
                let mut clear_color_value = vk::ClearColorValue::default();
                clear_color_value.float32 = [r, g, b, a];
                clear_value.color = clear_color_value;

                clear_value
            })];

        let rects = [vk::ClearRect::default()
            .rect(
                vk::Rect2D::default()
                    .offset(
                        vk::Offset2D::default()
                            .x(self.current_viewport.x as i32)
                            .y(self.current_viewport.y as i32),
                    )
                    .extent(
                        vk::Extent2D::default()
                            .width(self.current_viewport.width as u32)
                            .height(self.current_viewport.height as u32),
                    ),
            )
            .base_array_layer(0)
            .layer_count(1)];

        unsafe {
            self.context.device().cmd_clear_attachments(
                *self.command_buffer.handle(),
                &clear_attachments,
                &rects,
            );
        }

        self
    }

    pub fn set_viewport(
        &mut self,
        width: f32,
        height: f32,
        min_depth: f32,
        max_depth: f32,
    ) -> &mut Self {
        unsafe {
            let viewport = vk::Viewport::default()
                .width(width)
                .height(height)
                .min_depth(min_depth)
                .max_depth(max_depth);

            self.context
                .device()
                .cmd_set_viewport(*self.command_buffer.handle(), 0, &[viewport]);

            self.current_viewport = viewport;
        }

        self
    }

    pub fn set_scissor(&mut self, width: f32, height: f32) -> &mut Self {
        unsafe {
            let scissor = vk::Rect2D::default().extent(
                vk::Extent2D::default()
                    .width(width as u32)
                    .height(height as u32),
            );

            self.context
                .device()
                .cmd_set_scissor(*self.command_buffer.handle(), 0, &[scissor]);
        }

        self
    }

    pub fn transfer_image_layout(
        &mut self,
        image: &Arc<Image>,
        image_view: &Arc<ImageView>,
        new_layout: vk::ImageLayout,
    ) -> &mut Self {
        unsafe {
            let fence = Fence::new(self.context.clone(), false).unwrap();

            let command_buffer = CommandBuffer::new(self.context.clone()).unwrap();

            let command_buffer_begin_info = vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);

            self.context
                .device()
                .begin_command_buffer(*command_buffer.handle(), &command_buffer_begin_info)
                .unwrap();

            let image_memory_barriers = [general_image_memory_barrier(
                image,
                image_view,
                vk::ImageLayout::UNDEFINED,
                new_layout,
            )];

            let dependency_info =
                vk::DependencyInfo::default().image_memory_barriers(&image_memory_barriers);

            self.context
                .device()
                .cmd_pipeline_barrier2(*command_buffer.handle(), &dependency_info);

            self.context
                .device()
                .end_command_buffer(*command_buffer.handle())
                .unwrap();

            let command_buffer_submit_infos =
                [vk::CommandBufferSubmitInfo::default().command_buffer(*command_buffer.handle())];

            let submit_infos =
                [vk::SubmitInfo2::default().command_buffer_infos(&command_buffer_submit_infos)];

            self.context
                .device()
                .queue_submit2(
                    *self.context.graphics_queue().handle(),
                    &submit_infos,
                    *fence.handle(),
                )
                .unwrap();
            self.context
                .device()
                .wait_for_fences(&[*fence.handle()], true, u64::MAX)
                .unwrap();
        }

        self
    }

    pub fn bind_graphics_pipeline(
        &mut self,
        graphics_pipeline: &Arc<GraphicsPipeline>,
    ) -> &mut Self {
        unsafe {
            self.context.device().cmd_bind_pipeline(
                *self.command_buffer.handle(),
                vk::PipelineBindPoint::GRAPHICS,
                *graphics_pipeline.handle(),
            );
        }

        self.current_graphics_pipeline = Some(graphics_pipeline.clone());

        self
    }

    pub fn bind_image_descriptor_set(
        &mut self,
        descriptor_set: &Arc<ImageDescriptorSet>,
    ) -> &mut Self {
        unsafe {
            self.context.device().cmd_bind_descriptor_sets(
                *self.command_buffer.handle(),
                vk::PipelineBindPoint::GRAPHICS,
                *self
                    .current_graphics_pipeline
                    .as_ref()
                    .expect("Pass currently has no bound graphics pipeline")
                    .layout(),
                0,
                &[*descriptor_set.handle()],
                &[],
            );
        }

        self
    }

    pub fn draw(&mut self, vertex_count: u32, instance_count: u32) -> &mut Self {
        unsafe {
            self.context.device().cmd_draw(
                *self.command_buffer.handle(),
                vertex_count,
                instance_count,
                0,
                0,
            );
        }

        self
    }

    pub fn draw_indexed(&mut self, index_count: u32, instance_count: u32) -> &mut Self {
        unsafe {
            self.context.device().cmd_draw_indexed(
                *self.command_buffer.handle(),
                index_count,
                instance_count,
                0,
                0,
                0,
            );
        }

        self
    }

    pub fn push_constants<T>(&mut self, values: &[T]) -> &mut Self {
        unsafe {
            let values = values.as_ptr().cast::<u8>().cast_slice(size_of_val(values));

            self.context.device().cmd_push_constants(
                *self.command_buffer.handle(),
                *self
                    .current_graphics_pipeline
                    .as_ref()
                    .expect("Pass currently has no bound graphics pipeline")
                    .layout(),
                vk::ShaderStageFlags::VERTEX,
                0,
                &*values,
            );
        }

        self
    }
}

fn general_image_memory_barrier<'a>(
    image: &Arc<Image>,
    image_view: &Arc<ImageView>,
    old_layout: vk::ImageLayout,
    new_layout: vk::ImageLayout,
) -> vk::ImageMemoryBarrier2<'a> {
    vk::ImageMemoryBarrier2::default()
        .src_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
        .src_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
        .dst_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
        .dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
        .old_layout(old_layout)
        .new_layout(new_layout)
        .image(*image.handle())
        .subresource_range(image_view.subresource_range())
}
