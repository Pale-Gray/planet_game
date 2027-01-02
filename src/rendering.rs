#![allow(unused)]

use std::{
    collections::HashMap,
    ffi::{CStr, c_char},
    fs::File,
    io::Read,
    path::PathBuf,
    rc::Rc,
};

use ash::vk;
use glam::{BVec2, IVec2, IVec3, Vec2};
use sdl3_sys::vulkan::SDL_Vulkan_GetInstanceExtensions;
use toml::{Table, Value};

pub mod vulkan;
use crate::{
    rendering::vulkan::{
        Buffer, CommandBuffer, Device, Fence, GraphicsPipeline, Image, Instance, Queue, Sampler,
        Semaphore, general_buffer_memory_barrier, general_memory_barrier,
    },
    sdl,
};

const DESCRIPTOR_POOL_COUNT: u32 = 4096;

pub struct Context {
    window: sdl::Window,
    descriptor_pool: vk::DescriptorPool,
    command_pool: vk::CommandPool,
    compiler: shaderc::Compiler,
    allocator: vk_mem::Allocator,
    graphics_queue: Queue,
    physical_device: vk::PhysicalDevice,
    device: Device,
    instance: Instance,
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

    pub fn graphics_queue(&self) -> &Queue {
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

pub struct Rendergraph {
    context: Rc<Context>,
    command_buffer: Rc<CommandBuffer>,
    started: bool,
    ended: bool,
}

impl Rendergraph {
    pub fn new(context: Rc<Context>) -> Self {
        let command_buffer = Rc::new(CommandBuffer::new(context.clone()).unwrap());

        Self {
            context,
            command_buffer,
            started: false,
            ended: false,
        }
    }

    pub fn start(&mut self) -> &mut Self {
        if self.started {
            panic!("Rendergraph is already started")
        }

        self.started = true;
        self.ended = false;

        unsafe {
            let command_buffer_begin_info = vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);

            self.context
                .device()
                .begin_command_buffer(self.command_buffer.handle(), &command_buffer_begin_info)
                .unwrap();
        }

        self
    }

    pub fn end(
        &mut self,
        image_acquired_semaphore: &Semaphore,
        render_complete_semaphore: &Semaphore,
        fence: &Fence,
    ) -> &mut Self {
        if self.ended {
            panic!("Rendergraph is already ended");
        }

        self.started = false;
        self.ended = true;

        unsafe {
            self.context
                .device()
                .end_command_buffer(self.command_buffer.handle())
                .unwrap();

            let wait_semaphore_infos = [vk::SemaphoreSubmitInfo::default()
                .semaphore(image_acquired_semaphore.handle())
                .stage_mask(vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)];

            let submit_infos =
                [vk::CommandBufferSubmitInfo::default()
                    .command_buffer(self.command_buffer.handle())];

            let signal_semaphore_infos = [vk::SemaphoreSubmitInfo::default()
                .semaphore(render_complete_semaphore.handle())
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
                    fence.handle(),
                )
                .unwrap();
        }

        self
    }

    /// begins a pass that uses attachments
    pub fn with_pass(
        &mut self,
        color_attachments: Vec<&Image>,
        depth_attachment: &Image,
        pass: impl FnOnce(&mut RendergraphPass),
    ) -> &mut Self {
        let num_attachments = color_attachments.len() + 1;

        let color_attachment_infos = color_attachments
            .iter()
            .map(|image| {
                vk::RenderingAttachmentInfo::default()
                    .image_view(image.image_view().handle())
                    .image_layout(vk::ImageLayout::GENERAL)
                    .load_op(vk::AttachmentLoadOp::LOAD)
                    .store_op(vk::AttachmentStoreOp::STORE)
            })
            .collect::<Vec<vk::RenderingAttachmentInfo>>();

        let depth_attachment_info = vk::RenderingAttachmentInfo::default()
            .image_view(depth_attachment.image_view().handle())
            .image_layout(vk::ImageLayout::GENERAL)
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(vk::AttachmentStoreOp::STORE);

        for color_attachment in &color_attachments {
            color_attachment.transfer_layout(
                &self.command_buffer,
                vk::ImageLayout::UNDEFINED,
                vk::ImageLayout::GENERAL,
            );
        }

        depth_attachment.transfer_layout(
            &self.command_buffer,
            vk::ImageLayout::UNDEFINED,
            vk::ImageLayout::GENERAL,
        );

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
            .color_attachments(&color_attachment_infos)
            .depth_attachment(&depth_attachment_info);

        unsafe {
            self.context
                .device
                .handle()
                .cmd_begin_rendering(self.command_buffer.handle(), &rendering_info);
        }

        let mut rendergraph_pass = RendergraphPass::new(
            self.context.clone(),
            self.command_buffer.clone(),
            &color_attachments,
            depth_attachment,
        );

        pass(&mut rendergraph_pass);

        unsafe {
            self.context
                .device()
                .cmd_end_rendering(self.command_buffer.handle());

            let memory_barriers = (0..num_attachments)
                .map(|_| general_memory_barrier())
                .collect::<Vec<vk::MemoryBarrier2>>();

            let dependency_info = vk::DependencyInfo::default().memory_barriers(&memory_barriers);

            self.context
                .device()
                .cmd_pipeline_barrier2(self.command_buffer.handle(), &dependency_info);
        }

        self
    }

    pub fn command_buffer(&self) -> &CommandBuffer {
        &self.command_buffer
    }
}

// =-------------------------=
// | rendergraph_pass struct |
// =-------------------------=

pub struct RendergraphPass<'a> {
    context: Rc<Context>,
    command_buffer: Rc<CommandBuffer>,
    color_attachments: &'a Vec<&'a Image>,
    depth_attachment: &'a Image,
    current_viewport: vk::Viewport,
}

impl<'a> RendergraphPass<'a> {
    pub fn new(
        context: Rc<Context>,
        command_buffer: Rc<CommandBuffer>,
        color_attachments: &'a Vec<&'a Image>,
        depth_attachment: &'a Image,
    ) -> Self {
        Self {
            context,
            command_buffer,
            color_attachments,
            depth_attachment,
            current_viewport: vk::Viewport::default(),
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

    pub fn bind_graphics_pipeline(&mut self, graphics_pipeline: &GraphicsPipeline) -> &mut Self {
        unsafe {
            self.context.device().cmd_bind_pipeline(
                self.command_buffer.handle(),
                vk::PipelineBindPoint::GRAPHICS,
                graphics_pipeline.handle(),
            );
        }

        self
    }

    pub fn bind_combined_image_sampler_descriptor_set(
        &mut self,
        descriptor_set: &CombinedImageSamplerDescriptorSet,
        graphics_pipeline: &GraphicsPipeline,
    ) -> &mut Self {
        unsafe {
            self.context.device().cmd_bind_descriptor_sets(
                self.command_buffer.handle(),
                vk::PipelineBindPoint::GRAPHICS,
                graphics_pipeline.layout(),
                0,
                &[descriptor_set.handle()],
                &[],
            );
        }

        self
    }

    /// Equivalent to Buffer::update(), but more idiomatic for pass method chaining
    pub fn update_buffer<T>(
        &mut self,
        buffer: &Buffer<T>,
        element_offset: usize,
        data: &[T],
    ) -> &mut Self {
        buffer.update(element_offset, data);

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

    pub fn push_constants<T>(
        &mut self,
        graphics_pipeline: &GraphicsPipeline,
        values: &[T],
    ) -> &mut Self {
        unsafe {
            let values = values.as_ptr().cast::<u8>().cast_slice(size_of_val(values));

            self.context.device().cmd_push_constants(
                self.command_buffer.handle(),
                graphics_pipeline.layout(),
                vk::ShaderStageFlags::VERTEX,
                0,
                &*values,
            );
        }

        self
    }
}

pub struct DescriptorSetImage {
    index: u32,
    image: Image,
    sampler: Sampler,
}

pub struct CombinedImageSamplerDescriptorSet {
    context: Rc<Context>,
    layout: vk::DescriptorSetLayout,
    handle: vk::DescriptorSet,
    images: HashMap<String, DescriptorSetImage>,
}

impl Drop for CombinedImageSamplerDescriptorSet {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping combined image sampler descriptor set");

        unsafe {
            self.context
                .device()
                .destroy_descriptor_set_layout(self.layout, None);
        }
    }
}

impl CombinedImageSamplerDescriptorSet {
    pub fn new(context: Rc<Context>) -> Self {
        unsafe {
            let binding = vk::DescriptorSetLayoutBinding::default()
                .binding(0)
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .descriptor_count(DESCRIPTOR_POOL_COUNT)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT);

            let mut layout_binding_flags_create_info =
                vk::DescriptorSetLayoutBindingFlagsCreateInfo::default()
                    .binding_flags(&[vk::DescriptorBindingFlags::VARIABLE_DESCRIPTOR_COUNT]);

            let layout_create_info = vk::DescriptorSetLayoutCreateInfo::default()
                .bindings(std::slice::from_ref(&binding))
                .push_next(&mut layout_binding_flags_create_info);

            let layout = context
                .device()
                .create_descriptor_set_layout(&layout_create_info, None)
                .unwrap();

            let mut variable_descriptor_count_allocate_info =
                vk::DescriptorSetVariableDescriptorCountAllocateInfo::default()
                    .descriptor_counts(&[DESCRIPTOR_POOL_COUNT]);

            let allocate_info = vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(context.descriptor_pool)
                .set_layouts(std::slice::from_ref(&layout))
                .push_next(&mut variable_descriptor_count_allocate_info);

            let handle = *context
                .device()
                .allocate_descriptor_sets(&allocate_info)
                .unwrap()
                .first()
                .unwrap();

            Self {
                context,
                layout,
                handle,
                images: HashMap::new(),
            }
        }
    }

    pub fn add_image(&mut self, name: &str, image: Image) -> &mut Self {
        self.images.insert(
            name.to_string(),
            DescriptorSetImage {
                index: 0,
                image,
                sampler: Sampler::new(
                    self.context.clone(),
                    vk::Filter::NEAREST,
                    vk::Filter::NEAREST,
                    vk::SamplerMipmapMode::LINEAR,
                )
                .unwrap(),
            },
        );

        self.update();

        self
    }

    pub fn remove_image(&mut self, name: &str) -> &mut Self {
        self.images.remove(name);

        self.update();

        self
    }

    pub fn update(&mut self) {
        let mut image_infos = Vec::new();

        for (index, image) in self.images.values_mut().enumerate() {
            image.index = index as u32;

            image_infos.push(
                vk::DescriptorImageInfo::default()
                    .sampler(image.sampler.handle())
                    .image_view(image.image.image_view().handle())
                    .image_layout(vk::ImageLayout::GENERAL),
            );
        }

        let write_descriptor_set = vk::WriteDescriptorSet::default()
            .dst_set(self.handle)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .image_info(&image_infos);

        unsafe {
            self.context
                .device()
                .update_descriptor_sets(std::slice::from_ref(&write_descriptor_set), &[]);
        }
    }

    pub fn image_index_for(&self, name: &str) -> Option<u32> {
        self.images.get(name).map(|image| image.index)
    }

    pub fn layout(&self) -> vk::DescriptorSetLayout {
        self.layout
    }

    pub fn handle(&self) -> vk::DescriptorSet {
        self.handle
    }
}

#[derive(Copy, Clone)]
pub struct AtlasBounds {
    pub original_position: IVec2,
    pub original_size: IVec2,
    pub position: IVec2,
    pub size: IVec2,
}

impl AtlasBounds {
    pub fn new(position: IVec2, size: IVec2) -> Self {
        Self {
            original_position: position,
            original_size: size,
            position,
            size,
        }
    }

    pub fn moved_relative(mut self, move_by: Vec2) -> Self {
        self.position += (self.original_size.as_vec2() * move_by).as_ivec2();

        self
    }

    pub fn scaled_relative(mut self, scale_by: Vec2) -> Self {
        self.size = (self.original_size.as_vec2() * scale_by).as_ivec2();

        self
    }

    pub fn scale_added_relative(mut self, scale_add_by: Vec2) -> Self {
        self.size += (self.original_size.as_vec2() * scale_add_by).as_ivec2();

        self
    }

    pub fn rotated_clockwise_new(mut self) -> Self {
        match self.size.is_negative_mask() {
            BVec2 { x: false, y: false } => {
                self.position.y = self.position.x;
                self.position.x = self.original_size.x;
                self.size.y *= -1;
            }
            _ => (),
        }

        self
    }

    pub fn rotated_clockwise(mut self) -> Self {
        match self.size.is_negative_mask() {
            BVec2 { x: false, y: false } => {
                self.position.x += self.original_size.x;
                self.size.x *= -1;
            }
            BVec2 { x: true, y: false } => {
                self.position.y += self.original_size.y;
                self.size.y *= -1;
            }
            BVec2 { x: true, y: true } => {
                self.position.x -= self.original_size.x;
                self.size.x *= -1;
            }
            BVec2 { x: false, y: true } => {
                self.position.y -= self.original_size.y;
                self.size.y *= -1;
            }
        }

        self
    }

    pub fn rotated_counterclockwise(mut self) -> Self {
        match self.size.is_negative_mask() {
            BVec2 { x: false, y: false } => {
                self.position.y += self.original_size.y;
                self.size.y *= -1;
            }
            BVec2 { x: false, y: true } => {
                self.position.x += self.original_size.x;
                self.size.x *= -1;
            }
            BVec2 { x: true, y: true } => {
                self.position.y -= self.original_size.y;
                self.size.y *= -1;
            }
            BVec2 { x: true, y: false } => {
                self.position.x -= self.original_size.x;
                self.size.x *= -1;
            }
        }

        self
    }
}

pub struct AtlasTags {
    image_file: String,
    bounds: HashMap<String, AtlasBounds>,
}

impl AtlasTags {
    pub fn new(path: PathBuf) -> Self {
        let mut toml_file = File::open(path).unwrap();
        let mut toml_file_string = String::new();
        toml_file.read_to_string(&mut toml_file_string).unwrap();

        let contents = toml_file_string.parse::<Table>().unwrap();

        let info_table = contents
            .get("info")
            .expect("Failed to find info table")
            .as_table()
            .unwrap();

        let tags_table = contents
            .get("tags")
            .expect("Failed to find tags table")
            .as_table()
            .unwrap();

        let image_file = info_table
            .get("filename")
            .expect("Failed to find filename value")
            .as_str()
            .unwrap()
            .to_string();

        let mut bounds = HashMap::new();

        for (name, rect) in tags_table
            .iter()
            .filter_map(|(key, value)| value.as_table().map(|v| (key, v)))
        {
            bounds.insert(
                name.clone(),
                AtlasBounds::new(
                    IVec2::new(
                        rect.get("x")
                            .expect("x value nonexistent")
                            .as_integer()
                            .expect("x value isn't an integer") as i32,
                        rect.get("y")
                            .expect("y value nonexistent")
                            .as_integer()
                            .expect("y value isn't an integer") as i32,
                    ),
                    IVec2::new(
                        rect.get("width")
                            .expect("width value nonexistent")
                            .as_integer()
                            .expect("width value isn't an integer") as i32,
                        rect.get("height")
                            .expect("height value nonexistent")
                            .as_integer()
                            .expect("height value isn't an integer") as i32,
                    ),
                ),
            );
        }

        Self { image_file, bounds }
    }

    pub fn get_bounds(&self, name: &str) -> Option<AtlasBounds> {
        self.bounds.get(name).cloned()
    }

    pub fn image_file(&self) -> &String {
        &self.image_file
    }
}
