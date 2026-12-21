use std::{
    cell::RefCell, collections::HashMap, ffi::c_char, fs::File, io::Read, path::PathBuf, rc::Rc,
};

use ash::{khr, vk};
use glam::IVec2;
use sdl3_sys::vulkan::SDL_Vulkan_GetInstanceExtensions;
use toml::{Table, Value};

pub mod vulkan;
use crate::{
    rendering::vulkan::{
        CommandBuffer, Device, Fence, GraphicsPipeline, Image, ImageDescriptorSet, ImageView,
        Instance, Queue, Semaphore, Swapchain,
    },
    sdl,
};

const DESCRIPTOR_POOL_COUNT: u32 = 4096;

pub struct Context {
    window: sdl::Window,
    graphics_queue: Rc<Queue>,
    descriptor_pool: vk::DescriptorPool,
    command_pool: vk::CommandPool,
    compiler: shaderc::Compiler,
    allocator: vk_mem::Allocator,
    physical_device: vk::PhysicalDevice,
    device: Rc<Device>,
    instance: Rc<Instance>,
    entry: ash::Entry,
}

impl Drop for Context {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping rendering context");

        unsafe {
            self.device.handle().device_wait_idle().unwrap();

            self.device
                .handle()
                .destroy_descriptor_pool(self.descriptor_pool, None);
            self.device
                .handle()
                .destroy_command_pool(self.command_pool, None);
        }
    }
}

impl Context {
    pub fn from_window(window: &sdl::Window) -> Result<Rc<Self>, vk::Result> {
        unsafe {
            let entry = ash::Entry::load().unwrap();

            let application_name = c"planet application";

            let application_info = vk::ApplicationInfo::default()
                .application_name(application_name)
                .api_version(vk::API_VERSION_1_3);

            let mut count = 0u32;
            let enabled_extensions =
                SDL_Vulkan_GetInstanceExtensions(std::ptr::from_mut(&mut count))
                    .cast_slice(count as usize)
                    .as_ref()
                    .unwrap()
                    .iter()
                    .map(|ptr| ptr.cast::<c_char>())
                    .collect::<Vec<*const c_char>>();

            let instance_create_info = vk::InstanceCreateInfo::default()
                .application_info(&application_info)
                .enabled_extension_names(&enabled_extensions);

            let instance = Instance::new(&entry, &instance_create_info)?;

            let physical_device = instance
                .handle()
                .enumerate_physical_devices()?
                .into_iter()
                .filter(|&physical_device| {
                    instance
                        .handle()
                        .get_physical_device_queue_family_properties(physical_device)
                        .iter()
                        .find(|queue_family_properties| {
                            queue_family_properties
                                .queue_flags
                                .contains(vk::QueueFlags::GRAPHICS)
                        })
                        .is_some()
                })
                .min_by_key(|&physical_device| {
                    let properties = instance
                        .handle()
                        .get_physical_device_properties(physical_device);

                    match properties.device_type {
                        vk::PhysicalDeviceType::DISCRETE_GPU => 0,
                        vk::PhysicalDeviceType::INTEGRATED_GPU => 1,
                        _ => 2,
                    }
                })
                .unwrap();

            let graphics_queue_family_index = instance
                .handle()
                .get_physical_device_queue_family_properties(physical_device)
                .iter()
                .enumerate()
                .find(|(_, queue_family_properties)| {
                    queue_family_properties
                        .queue_flags
                        .contains(vk::QueueFlags::GRAPHICS)
                })
                .map(|(index, _)| index as u32)
                .unwrap();

            let queue_priorities = [1.0];

            let device_queue_create_infos = [vk::DeviceQueueCreateInfo::default()
                .queue_family_index(graphics_queue_family_index)
                .queue_priorities(&queue_priorities)];

            let device_extensions = [vk::KHR_SWAPCHAIN_NAME.as_ptr()];

            let enabled_device_features =
                vk::PhysicalDeviceFeatures::default().sampler_anisotropy(true);

            let mut enabled_device_features_vk13 = vk::PhysicalDeviceVulkan13Features::default()
                .synchronization2(true)
                .dynamic_rendering(true);

            let mut enabled_device_features_vk12 = vk::PhysicalDeviceVulkan12Features::default()
                .scalar_block_layout(true)
                .descriptor_indexing(true)
                .shader_sampled_image_array_non_uniform_indexing(true)
                .descriptor_binding_variable_descriptor_count(true)
                .runtime_descriptor_array(true)
                .buffer_device_address(true);

            let device_create_info = vk::DeviceCreateInfo::default()
                .queue_create_infos(&device_queue_create_infos)
                .enabled_extension_names(&device_extensions)
                .enabled_features(&enabled_device_features)
                .push_next(&mut enabled_device_features_vk12)
                .push_next(&mut enabled_device_features_vk13);

            let device = Device::new(&instance, &physical_device, &device_create_info)?;

            let graphics_queue = Queue::new(&device.handle(), graphics_queue_family_index);

            let instance_handle = instance.handle();
            let device_handle = device.handle();

            let mut allocator_create_info =
                vk_mem::AllocatorCreateInfo::new(&instance_handle, &device_handle, physical_device);
            allocator_create_info.flags |= vk_mem::AllocatorCreateFlags::BUFFER_DEVICE_ADDRESS;

            let allocator = vk_mem::Allocator::new(allocator_create_info)?;

            let command_pool_create_info = vk::CommandPoolCreateInfo::default()
                .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER)
                .queue_family_index(graphics_queue_family_index);

            let command_pool = device
                .handle()
                .create_command_pool(&command_pool_create_info, None)?;

            let compiler = shaderc::Compiler::new().unwrap();

            let pool_sizes = [vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .descriptor_count(DESCRIPTOR_POOL_COUNT)];

            let descriptor_pool_create_info = vk::DescriptorPoolCreateInfo::default()
                .max_sets(1)
                .pool_sizes(&pool_sizes);

            let descriptor_pool = device
                .handle()
                .create_descriptor_pool(&descriptor_pool_create_info, None)?;

            Ok(Rc::new(Self {
                window: window.clone(),
                entry,
                instance,
                physical_device,
                device,
                graphics_queue,
                descriptor_pool,
                command_pool,
                allocator,
                compiler,
            }))
        }
    }

    pub fn entry(&self) -> &ash::Entry {
        &self.entry
    }

    pub fn window(&self) -> &sdl::Window {
        &self.window
    }

    pub fn instance(&self) -> ash::Instance {
        self.instance.handle()
    }

    pub fn physical_device(&self) -> &vk::PhysicalDevice {
        &self.physical_device
    }

    pub fn device(&self) -> ash::Device {
        self.device.handle()
    }

    pub fn graphics_queue(&self) -> &Rc<Queue> {
        &self.graphics_queue
    }

    pub fn allocator(&self) -> &vk_mem::Allocator {
        &self.allocator
    }

    pub fn compiler(&self) -> &shaderc::Compiler {
        &self.compiler
    }

    pub fn descriptor_pool(&self) -> &vk::DescriptorPool {
        &self.descriptor_pool
    }

    pub fn command_pool(&self) -> &vk::CommandPool {
        &self.command_pool
    }
}

#[derive(Clone)]
pub struct LinearRendergraph {
    context: Rc<Context>,
    swapchain: Rc<RefCell<Swapchain>>,
    fence: Rc<Fence>,
    image_acquired_semaphore: Rc<Semaphore>,
    render_complete_semaphores: Vec<Rc<Semaphore>>,
    command_buffer: Rc<CommandBuffer>,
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
    pub fn new(context: Rc<Context>, swapchain: Rc<RefCell<Swapchain>>) -> Self {
        let fence = Fence::new(context.clone(), true).unwrap();
        let image_acquired_semaphore = Semaphore::new(context.clone()).unwrap();
        let render_complete_semaphores = (0..swapchain.borrow().image_count())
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

    pub fn try_acquire_next_swapchain_image(&mut self) -> Result<(), vk::Result> {
        unsafe {
            let swapchain_device =
                khr::swapchain::Device::new(&self.context.instance(), &self.context.device());

            let (acquired_image_index, suboptimal) = swapchain_device
                .acquire_next_image(
                    self.swapchain.borrow().handle(),
                    u64::MAX,
                    self.image_acquired_semaphore.handle(),
                    vk::Fence::null(),
                )
                .unwrap();

            self.acquired_image_index = acquired_image_index as usize;

            if suboptimal {
                Err(vk::Result::SUBOPTIMAL_KHR)
            } else {
                Ok(())
            }
        }
    }

    pub fn start(&mut self) -> &mut Self {
        self.fence.wait().unwrap();
        self.fence.reset().unwrap();

        unsafe {
            let command_buffer_begin_info = vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);

            self.context
                .device()
                .begin_command_buffer(self.command_buffer.handle(), &command_buffer_begin_info)
                .unwrap();

            let image_memory_barriers = [general_image_memory_barrier(
                self.swapchain.borrow().depth_image(),
                vk::ImageLayout::UNDEFINED,
                vk::ImageLayout::GENERAL,
            )];

            let dependency_info =
                vk::DependencyInfo::default().image_memory_barriers(&image_memory_barriers);

            self.context
                .device()
                .cmd_pipeline_barrier2(self.command_buffer.handle(), &dependency_info);
        }

        self
    }

    pub fn end(&mut self) -> &mut Self {
        unsafe {
            let image_memory_barriers = [general_image_memory_barrier(
                self.swapchain
                    .borrow()
                    .image(self.acquired_image_index)
                    .unwrap(),
                vk::ImageLayout::GENERAL,
                vk::ImageLayout::PRESENT_SRC_KHR,
            )];

            let dependency_info =
                vk::DependencyInfo::default().image_memory_barriers(&image_memory_barriers);

            self.context
                .device()
                .cmd_pipeline_barrier2(self.command_buffer.handle(), &dependency_info);

            self.context
                .device()
                .end_command_buffer(self.command_buffer.handle())
                .unwrap();

            let wait_semaphore_infos = [vk::SemaphoreSubmitInfo::default()
                .semaphore(self.image_acquired_semaphore.handle())
                .stage_mask(vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)];

            let submit_infos =
                [vk::CommandBufferSubmitInfo::default()
                    .command_buffer(self.command_buffer.handle())];

            let signal_semaphore_infos = [vk::SemaphoreSubmitInfo::default()
                .semaphore(
                    self.render_complete_semaphores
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
                    self.context.graphics_queue().handle(),
                    &[submit_info],
                    self.fence.handle(),
                )
                .unwrap();
        }

        self
    }

    pub fn present(&mut self) -> &mut Self {
        unsafe {
            let wait_semaphores = [self
                .render_complete_semaphores
                .get(self.acquired_image_index)
                .unwrap()
                .handle()];

            let swapchains = [self.swapchain.borrow().handle()];

            let image_indices = [self.acquired_image_index as u32];

            let present_info = vk::PresentInfoKHR::default()
                .wait_semaphores(&wait_semaphores)
                .swapchains(&swapchains)
                .image_indices(&image_indices);

            let swapchain_device =
                khr::swapchain::Device::new(&self.context.instance(), &self.context.device());
            swapchain_device
                .queue_present(self.context.graphics_queue().handle(), &present_info)
                .unwrap();
        }

        self
    }

    /// begins a pass that uses attachments
    pub fn with_pass(
        &mut self,
        attachments: Option<Vec<(&Rc<Image>, &Rc<ImageView>)>>,
        pass: impl FnOnce(&mut RendergraphPass),
    ) -> &mut Self {
        let mut color_attachments = Vec::new();
        let mut image_memory_barriers = Vec::new();

        if let Some(attachments) = attachments {
            for (image, view) in attachments {
                color_attachments.push(
                    vk::RenderingAttachmentInfo::default()
                        .image_view(view.handle())
                        .image_layout(vk::ImageLayout::GENERAL)
                        .load_op(vk::AttachmentLoadOp::LOAD)
                        .store_op(vk::AttachmentStoreOp::STORE),
                );

                image_memory_barriers.push(general_image_memory_barrier(
                    image,
                    vk::ImageLayout::UNDEFINED,
                    vk::ImageLayout::GENERAL,
                ));
            }
        } else {
            color_attachments.push(
                vk::RenderingAttachmentInfo::default()
                    .image_view(
                        self.swapchain
                            .borrow()
                            .image_view(self.acquired_image_index)
                            .unwrap()
                            .handle(),
                    )
                    .image_layout(vk::ImageLayout::GENERAL)
                    .load_op(vk::AttachmentLoadOp::LOAD)
                    .store_op(vk::AttachmentStoreOp::STORE),
            );

            image_memory_barriers.push(general_image_memory_barrier(
                self.swapchain
                    .borrow()
                    .image(self.acquired_image_index)
                    .unwrap(),
                vk::ImageLayout::UNDEFINED,
                vk::ImageLayout::GENERAL,
            ));
        }

        let dependency_info =
            vk::DependencyInfo::default().image_memory_barriers(&image_memory_barriers);

        unsafe {
            self.context
                .device()
                .cmd_pipeline_barrier2(self.command_buffer.handle(), &dependency_info);
        }

        let depth_attachment = vk::RenderingAttachmentInfo::default()
            .image_view(self.swapchain.borrow().depth_image_view().handle())
            .image_layout(vk::ImageLayout::GENERAL)
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(vk::AttachmentStoreOp::STORE);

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
                .cmd_begin_rendering(self.command_buffer.handle(), &rendering_info);
        }

        pass(&mut RendergraphPass::new(
            self.context.clone(),
            self.swapchain.clone(),
            self.command_buffer.clone(),
        ));

        unsafe {
            self.context
                .device()
                .cmd_end_rendering(self.command_buffer.handle());

            let mut memory_barriers = Vec::new();

            for _ in image_memory_barriers {
                memory_barriers.push(general_memory_barrier());
            }

            let dependency_info = vk::DependencyInfo::default().memory_barriers(&memory_barriers);

            self.context
                .device()
                .cmd_pipeline_barrier2(self.command_buffer.handle(), &dependency_info);
        }
        self
    }
}

// =-------------------------=
// | rendergraph_pass struct |
// =-------------------------=

pub struct RendergraphPass {
    context: Rc<Context>,
    swapchain: Rc<RefCell<Swapchain>>,
    command_buffer: Rc<CommandBuffer>,
    current_viewport: vk::Viewport,
    current_graphics_pipeline: Option<Rc<GraphicsPipeline>>,
}

impl RendergraphPass {
    pub fn new(
        context: Rc<Context>,
        swapchain: Rc<RefCell<Swapchain>>,
        command_buffer: Rc<CommandBuffer>,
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
                self.command_buffer.handle(),
                &clear_attachments,
                &rects,
            );
        }

        self
    }

    pub fn clear_depth_attachment(&mut self) -> &mut Self {
        let clear_attachments = [vk::ClearAttachment::default()
            .aspect_mask(vk::ImageAspectFlags::DEPTH)
            .clear_value({
                let mut clear_value = vk::ClearValue::default();
                let clear_depth_value = vk::ClearDepthStencilValue::default().depth(1.0);

                clear_value.depth_stencil = clear_depth_value;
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
                self.command_buffer.handle(),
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
                .cmd_set_viewport(self.command_buffer.handle(), 0, &[viewport]);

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
                .cmd_set_scissor(self.command_buffer.handle(), 0, &[scissor]);
        }

        self
    }

    pub fn transfer_image_layout(
        &mut self,
        image: &Rc<Image>,
        new_layout: vk::ImageLayout,
    ) -> &mut Self {
        unsafe {
            let fence = Fence::new(self.context.clone(), false).unwrap();

            let command_buffer = CommandBuffer::new(self.context.clone()).unwrap();

            let command_buffer_begin_info = vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);

            self.context
                .device()
                .begin_command_buffer(command_buffer.handle(), &command_buffer_begin_info)
                .unwrap();

            let image_memory_barriers = [general_image_memory_barrier(
                image,
                vk::ImageLayout::UNDEFINED,
                new_layout,
            )];

            let dependency_info =
                vk::DependencyInfo::default().image_memory_barriers(&image_memory_barriers);

            self.context
                .device()
                .cmd_pipeline_barrier2(command_buffer.handle(), &dependency_info);

            self.context
                .device()
                .end_command_buffer(command_buffer.handle())
                .unwrap();

            let command_buffer_submit_infos =
                [vk::CommandBufferSubmitInfo::default().command_buffer(command_buffer.handle())];

            let submit_infos =
                [vk::SubmitInfo2::default().command_buffer_infos(&command_buffer_submit_infos)];

            self.context
                .device()
                .queue_submit2(
                    self.context.graphics_queue().handle(),
                    &submit_infos,
                    fence.handle(),
                )
                .unwrap();
            self.context
                .device()
                .wait_for_fences(&[fence.handle()], true, u64::MAX)
                .unwrap();
        }

        self
    }

    pub fn bind_graphics_pipeline(
        &mut self,
        graphics_pipeline: &Rc<GraphicsPipeline>,
    ) -> &mut Self {
        unsafe {
            self.context.device().cmd_bind_pipeline(
                self.command_buffer.handle(),
                vk::PipelineBindPoint::GRAPHICS,
                graphics_pipeline.handle(),
            );
        }

        self.current_graphics_pipeline = Some(graphics_pipeline.clone());

        self
    }

    pub fn bind_image_descriptor_set(
        &mut self,
        descriptor_set: &Rc<ImageDescriptorSet>,
    ) -> &mut Self {
        unsafe {
            self.context.device().cmd_bind_descriptor_sets(
                self.command_buffer.handle(),
                vk::PipelineBindPoint::GRAPHICS,
                *self
                    .current_graphics_pipeline
                    .as_ref()
                    .expect("Pass currently has no bound graphics pipeline")
                    .layout(),
                0,
                &[descriptor_set.handle()],
                &[],
            );
        }

        self
    }

    pub fn draw(&mut self, vertex_count: u32, instance_count: u32) -> &mut Self {
        unsafe {
            self.context.device().cmd_draw(
                self.command_buffer.handle(),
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
                self.command_buffer.handle(),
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
                self.command_buffer.handle(),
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

pub struct AtlasRect {
    pub position: IVec2,
    pub size: IVec2,
}

pub struct TaggedTextureAtlas {
    image: Rc<Image>,
    rects: HashMap<String, AtlasRect>,
}

impl TaggedTextureAtlas {
    pub fn from_file(context: Rc<Context>, file: PathBuf) -> Result<Self, ()> {
        let mut toml_file = File::open(file).unwrap();
        let mut toml_file_string = String::new();
        toml_file.read_to_string(&mut toml_file_string).unwrap();

        let contents = toml_file_string.parse::<Table>().unwrap();

        if let Some(Value::Table(info)) = contents.get("info") {
            let image = Image::from_file(
                context.clone(),
                vk::Format::R8G8B8A8_SRGB,
                info.get("filename").unwrap().as_str().unwrap().into(),
            )
            .unwrap();

            let mut rects = HashMap::new();

            if let Some(Value::Table(tags)) = contents.get("tags") {
                for (key, rect) in tags
                    .iter()
                    .filter(|(_, value)| value.is_table())
                    .map(|(key, value)| (key, value.as_table().unwrap()))
                {
                    rects.insert(
                        key.to_string(),
                        AtlasRect {
                            position: IVec2::new(
                                rect.get("x").unwrap().as_integer().unwrap() as i32,
                                rect.get("y").unwrap().as_integer().unwrap() as i32,
                            ),
                            size: IVec2::new(
                                rect.get("width").unwrap().as_integer().unwrap() as i32,
                                rect.get("height").unwrap().as_integer().unwrap() as i32,
                            ),
                        },
                    );
                }
            }

            println!("created tagged atlas from file with {} tags", rects.len());

            Ok(Self { image, rects })
        } else {
            Err(())
        }
    }
}

fn general_image_memory_barrier<'a>(
    image: &Rc<Image>,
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
        .image(image.handle())
        .subresource_range(
            vk::ImageSubresourceRange::default()
                .layer_count(image.layer_count())
                .level_count(image.mip_levels())
                .aspect_mask(aspect_mask_from_format(image.format())),
        )
}

fn aspect_mask_from_format(format: vk::Format) -> vk::ImageAspectFlags {
    match format {
        vk::Format::D32_SFLOAT_S8_UINT | vk::Format::D16_UNORM_S8_UINT => {
            vk::ImageAspectFlags::DEPTH | vk::ImageAspectFlags::STENCIL
        }
        vk::Format::D32_SFLOAT | vk::Format::D16_UNORM => vk::ImageAspectFlags::DEPTH,
        vk::Format::S8_UINT => vk::ImageAspectFlags::STENCIL,
        _ => vk::ImageAspectFlags::COLOR,
    }
}

fn general_memory_barrier<'a>() -> vk::MemoryBarrier2<'a> {
    vk::MemoryBarrier2::default()
        .src_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
        .src_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
        .dst_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
        .dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
}
