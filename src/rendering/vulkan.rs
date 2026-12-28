use crate::rendering::Context;
use ash::{khr, vk};
use image::ImageReader;
use std::collections::HashMap;
use std::ffi::c_void;
use std::fs::File;
use std::io::Read;
use std::marker::PhantomData;
use std::path::PathBuf;
use std::range::RangeInclusive;
use std::rc::Rc;
use vk_mem::Alloc;

pub struct Queue {
    handle: vk::Queue,
    family_index: u32,
}

impl Queue {
    pub fn new(device: &ash::Device, family_index: u32) -> Self {
        unsafe {
            let handle = device.get_device_queue(family_index, 0);

            Self {
                handle,
                family_index,
            }
        }
    }

    pub fn handle(&self) -> vk::Queue {
        self.handle
    }

    pub fn family_index(&self) -> u32 {
        self.family_index
    }
}

pub struct Swapchain {
    context: Rc<Context>,
    handle: vk::SwapchainKHR,
    swapchain_image_format: vk::Format,
    swapchain_images: Vec<Image>,
    depth_image: Image,
    surface_handle: vk::SurfaceKHR,
}

impl Drop for Swapchain {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping swapchain");

        unsafe {
            let swapchain_device =
                khr::swapchain::Device::new(&self.context.instance(), &self.context.device());
            let surface_instance =
                khr::surface::Instance::new(self.context.entry(), &self.context.instance());

            swapchain_device.destroy_swapchain(self.handle, None);
            surface_instance.destroy_surface(self.surface_handle, None);
        }
    }
}

impl Swapchain {
    pub fn new(context: Rc<Context>) -> Result<Self, vk::Result> {
        unsafe {
            let (window_width, window_height) = context.window().pixel_size().unwrap();

            let surface_instance =
                khr::surface::Instance::new(context.entry(), &context.instance());

            let extent = vk::Extent2D::default()
                .width(window_width as u32)
                .height(window_height as u32);

            let surface_handle = context
                .window()
                .create_surface(context.instance().handle())
                .unwrap();

            let surface_capabilities = surface_instance.get_physical_device_surface_capabilities(
                *context.physical_device(),
                surface_handle,
            )?;

            let swapchain_image_format = vk::Format::B8G8R8A8_SRGB;

            let swapchain_create_info = vk::SwapchainCreateInfoKHR::default()
                .surface(surface_handle)
                .min_image_count(surface_capabilities.min_image_count)
                .image_format(swapchain_image_format)
                .image_color_space(vk::ColorSpaceKHR::SRGB_NONLINEAR)
                .image_extent(extent)
                .image_array_layers(1)
                .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
                .pre_transform(vk::SurfaceTransformFlagsKHR::IDENTITY)
                .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
                .present_mode(vk::PresentModeKHR::FIFO);

            let swapchain_device =
                khr::swapchain::Device::new(&context.instance(), &context.device());

            let handle = swapchain_device.create_swapchain(&swapchain_create_info, None)?;

            let swapchain_images = swapchain_device
                .get_swapchain_images(handle)?
                .iter()
                .map(|&handle| Image::from_handle(context.clone(), handle, swapchain_image_format))
                .collect::<Vec<Image>>();

            let depth_format = [vk::Format::D32_SFLOAT, vk::Format::D16_UNORM]
                .into_iter()
                .find(|&format| {
                    let format_properties = context
                        .instance()
                        .get_physical_device_format_properties(*context.physical_device(), format);

                    format_properties
                        .optimal_tiling_features
                        .contains(vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT)
                })
                .unwrap();

            let depth_image =
                Image::new(context.clone(), depth_format, extent.width, extent.height)?;

            Ok(Self {
                context,
                handle,
                swapchain_image_format,
                swapchain_images,
                depth_image,
                surface_handle,
            })
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        unsafe {
            self.context.device().device_wait_idle().unwrap();

            let surface_instance =
                khr::surface::Instance::new(self.context.entry(), &self.context.instance());

            let surface_capabilities = surface_instance
                .get_physical_device_surface_capabilities(
                    *self.context.physical_device(),
                    self.surface_handle,
                )
                .unwrap();

            let extent = vk::Extent2D::default().width(width).height(height);

            let swapchain_create_info = vk::SwapchainCreateInfoKHR::default()
                .old_swapchain(self.handle)
                .surface(self.surface_handle)
                .min_image_count(surface_capabilities.min_image_count)
                .image_format(self.swapchain_image_format)
                .image_color_space(vk::ColorSpaceKHR::SRGB_NONLINEAR)
                .image_extent(extent)
                .image_array_layers(1)
                .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
                .pre_transform(vk::SurfaceTransformFlagsKHR::IDENTITY)
                .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
                .present_mode(vk::PresentModeKHR::FIFO);

            let swapchain_device =
                khr::swapchain::Device::new(&self.context.instance(), &self.context.device());

            let old_swapchain = self.handle;

            self.handle = swapchain_device
                .create_swapchain(&swapchain_create_info, None)
                .unwrap();

            swapchain_device.destroy_swapchain(old_swapchain, None);

            self.swapchain_images = swapchain_device
                .get_swapchain_images(self.handle)
                .unwrap()
                .iter()
                .map(|&handle| {
                    Image::from_handle(self.context.clone(), handle, self.swapchain_image_format)
                })
                .collect::<Vec<Image>>();

            let depth_format = [vk::Format::D32_SFLOAT, vk::Format::D16_UNORM]
                .into_iter()
                .find(|&format| {
                    let format_properties = self
                        .context
                        .instance()
                        .get_physical_device_format_properties(
                            *self.context.physical_device(),
                            format,
                        );

                    format_properties
                        .optimal_tiling_features
                        .contains(vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT)
                })
                .unwrap();

            self.depth_image = Image::new(
                self.context.clone(),
                depth_format,
                extent.width,
                extent.height,
            )
            .unwrap();
        }
    }

    pub fn acquire_next_image(
        &mut self,
        signal_semaphore: Option<&Semaphore>,
    ) -> Result<(&mut Image, &mut Image, u32), vk::Result> {
        let fence = Fence::new(self.context.clone(), false).unwrap();

        unsafe {
            let swapchain_device = khr::swapchain::Device::new(
                &self.context.instance.handle,
                &self.context.device.handle,
            );

            match swapchain_device.acquire_next_image(
                self.handle,
                u64::MAX,
                if let Some(semaphore) = signal_semaphore {
                    semaphore.handle
                } else {
                    vk::Semaphore::null()
                },
                fence.handle,
            ) {
                Ok((index, suboptimal)) => {
                    fence.wait().unwrap();

                    if suboptimal {
                        Err(vk::Result::SUBOPTIMAL_KHR)
                    } else {
                        Ok((
                            &mut self.depth_image,
                            self.swapchain_images.get_mut(index as usize).unwrap(),
                            index,
                        ))
                    }
                }
                Err(error) => Err(error),
            }
        }
    }

    /// note: returns if the swapchain is suboptimal or not
    pub fn present(
        &self,
        image_index: u32,
        wait_semaphores: Vec<&Semaphore>,
    ) -> Result<(), vk::Result> {
        unsafe {
            let wait_semaphores = wait_semaphores
                .iter()
                .map(|semaphore| semaphore.handle)
                .collect::<Vec<vk::Semaphore>>();

            let present_info = vk::PresentInfoKHR::default()
                .wait_semaphores(&wait_semaphores)
                .swapchains(std::slice::from_ref(&self.handle))
                .image_indices(std::slice::from_ref(&image_index));

            let swapchain_device =
                khr::swapchain::Device::new(&self.context.instance(), &self.context.device());

            match swapchain_device
                .queue_present(self.context.graphics_queue().handle(), &present_info)
            {
                Ok(suboptimal) => {
                    if suboptimal {
                        Err(vk::Result::SUBOPTIMAL_KHR)
                    } else {
                        Ok(())
                    }
                }
                Err(err) => Err(err),
            }
        }
    }

    pub fn handle(&self) -> vk::SwapchainKHR {
        self.handle
    }

    pub fn image_count(&self) -> usize {
        self.swapchain_images.len()
    }

    pub fn depth_image(&mut self) -> &mut Image {
        &mut self.depth_image
    }

    pub fn depth_format(&self) -> vk::Format {
        self.depth_image.format
    }

    pub fn image_format(&self) -> vk::Format {
        self.swapchain_image_format
    }
}

pub struct Image {
    context: Rc<Context>,
    allocation: Option<vk_mem::Allocation>,
    handle: vk::Image,
    format: vk::Format,
    mip_levels: u32,
    layer_count: u32,
    image_view: ImageView,
}

impl Drop for Image {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping image");

        unsafe {
            if let Some(mut allocation) = self.allocation {
                self.context
                    .allocator()
                    .destroy_image(self.handle, &mut allocation);
            }
        }
    }
}

impl Image {
    pub fn new(
        context: Rc<Context>,
        format: vk::Format,
        width: u32,
        height: u32,
    ) -> Result<Self, vk::Result> {
        unsafe {
            let usage = image_usage_from_format(format)
                | vk::ImageUsageFlags::TRANSFER_SRC
                | vk::ImageUsageFlags::TRANSFER_DST
                | vk::ImageUsageFlags::SAMPLED;

            let image_create_info = vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(format)
                .extent(vk::Extent3D::default().width(width).height(height).depth(1))
                .mip_levels(1)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(usage);

            let allocation_create_info = vk_mem::AllocationCreateInfo {
                flags: vk_mem::AllocationCreateFlags::DEDICATED_MEMORY,
                usage: vk_mem::MemoryUsage::Auto,
                ..Default::default()
            };

            let (handle, allocation) = context
                .allocator()
                .create_image(&image_create_info, &allocation_create_info)?;

            let image_view = ImageView::from_parts(context.clone(), format, 1, 1, handle)?;

            Ok(Self {
                context,
                allocation: Some(allocation),
                handle,
                format,
                mip_levels: 1,
                layer_count: 1,
                image_view,
            })
        }
    }

    pub fn from_file(
        context: Rc<Context>,
        format: vk::Format,
        file: PathBuf,
    ) -> Result<Self, vk::Result> {
        let image_data = ImageReader::open(file)
            .unwrap()
            .decode()
            .expect("Failed to decode file {file}");

        let (width, height) = (image_data.width(), image_data.height());

        let mut image = Self::new(context.clone(), format, width, height).unwrap();

        let command_buffer = CommandBuffer::new(context.clone()).unwrap();

        let image_data = Buffer::mapped_from_slice(context.clone(), image_data.as_bytes()).unwrap();

        unsafe {
            let begin_info = vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);

            context
                .device()
                .begin_command_buffer(command_buffer.handle(), &begin_info)
                .unwrap();

            let image_memory_barriers = [vk::ImageMemoryBarrier2::default()
                .src_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
                .src_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
                .dst_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
                .dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::GENERAL)
                .image(image.handle())
                .subresource_range(
                    vk::ImageSubresourceRange::default()
                        .level_count(image.mip_levels)
                        .layer_count(image.layer_count)
                        .aspect_mask(aspect_mask_from_format(format)),
                )];

            let dependency_info =
                vk::DependencyInfo::default().image_memory_barriers(&image_memory_barriers);

            context
                .device()
                .cmd_pipeline_barrier2(command_buffer.handle, &dependency_info);

            let copy_regions = [vk::BufferImageCopy::default()
                .image_subresource(
                    vk::ImageSubresourceLayers::default()
                        .aspect_mask(aspect_mask_from_format(format))
                        .mip_level(0)
                        .base_array_layer(0)
                        .layer_count(1),
                )
                .image_extent(vk::Extent3D::default().width(width).height(height).depth(1))];

            context.device().cmd_copy_buffer_to_image(
                command_buffer.handle,
                image_data.handle,
                image.handle,
                vk::ImageLayout::GENERAL,
                &copy_regions,
            );

            context
                .device()
                .end_command_buffer(command_buffer.handle)
                .unwrap();

            let command_buffers = [command_buffer.handle];

            let submit_infos = [vk::SubmitInfo::default().command_buffers(&command_buffers)];

            let fence = Fence::new(context.clone(), false).unwrap();

            context
                .device()
                .queue_submit(context.graphics_queue.handle, &submit_infos, fence.handle)
                .unwrap();

            context
                .device()
                .wait_for_fences(&[fence.handle], true, u64::MAX)
                .unwrap();
        }

        Ok(image)
    }

    pub fn from_handle(context: Rc<Context>, handle: vk::Image, format: vk::Format) -> Self {
        let image_view = ImageView::from_parts(context.clone(), format, 1, 1, handle).unwrap();

        Self {
            context,
            allocation: None,
            handle,
            format,
            mip_levels: 1,
            layer_count: 1,
            image_view,
        }
    }

    pub fn transfer_layout(
        &self,
        command_buffer: &CommandBuffer,
        old_layout: vk::ImageLayout,
        new_layout: vk::ImageLayout,
    ) {
        let image_memory_barrier = general_image_memory_barrier(self, old_layout, new_layout);

        let dependency_info = vk::DependencyInfo::default()
            .image_memory_barriers(std::slice::from_ref(&image_memory_barrier));

        unsafe {
            self.context
                .device()
                .cmd_pipeline_barrier2(command_buffer.handle(), &dependency_info);
        }
    }

    pub fn handle(&self) -> vk::Image {
        self.handle
    }

    pub fn image_view(&self) -> &ImageView {
        &self.image_view
    }

    pub fn format(&self) -> vk::Format {
        self.format
    }

    pub fn mip_levels(&self) -> u32 {
        self.mip_levels
    }

    pub fn layer_count(&self) -> u32 {
        self.layer_count
    }
}

pub enum AttachmentKind {
    Color,
    Depth,
    Stencil,
}

pub struct ImageView {
    context: Rc<Context>,
    handle: vk::ImageView,
    format: vk::Format,
    subresource_range: vk::ImageSubresourceRange,
}

impl Drop for ImageView {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping image view");

        unsafe {
            self.context.device().destroy_image_view(self.handle, None);
        }
    }
}

impl ImageView {
    pub fn new(context: Rc<Context>, image: &Image) -> Result<Self, vk::Result> {
        unsafe {
            let subresource_range = vk::ImageSubresourceRange::default()
                .aspect_mask(aspect_mask_from_format(image.format()))
                .level_count(image.mip_levels())
                .layer_count(image.layer_count());

            let image_view_create_info = vk::ImageViewCreateInfo::default()
                .image(image.handle())
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(image.format())
                .subresource_range(subresource_range);

            let handle = context
                .device()
                .create_image_view(&image_view_create_info, None)?;

            Ok(Self {
                context,
                handle,
                format: image.format(),
                subresource_range,
            })
        }
    }

    pub fn from_parts(
        context: Rc<Context>,
        format: vk::Format,
        level_count: u32,
        layer_count: u32,
        image_handle: vk::Image,
    ) -> Result<Self, vk::Result> {
        unsafe {
            let subresource_range = vk::ImageSubresourceRange::default()
                .aspect_mask(aspect_mask_from_format(format))
                .level_count(level_count)
                .layer_count(layer_count);

            let image_view_create_info = vk::ImageViewCreateInfo::default()
                .image(image_handle)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(format)
                .subresource_range(subresource_range);

            let handle = context
                .device()
                .create_image_view(&image_view_create_info, None)?;

            Ok(Self {
                context,
                handle,
                format,
                subresource_range,
            })
        }
    }

    pub fn handle(&self) -> vk::ImageView {
        self.handle
    }

    pub fn subresource_range(&self) -> vk::ImageSubresourceRange {
        self.subresource_range
    }

    pub fn attachment_kind(&self) -> AttachmentKind {
        match self.format {
            vk::Format::D32_SFLOAT_S8_UINT
            | vk::Format::D16_UNORM_S8_UINT
            | vk::Format::D32_SFLOAT
            | vk::Format::D16_UNORM => AttachmentKind::Depth,
            vk::Format::S8_UINT => AttachmentKind::Stencil,
            _ => AttachmentKind::Color,
        }
    }
}

pub struct Sampler {
    context: Rc<Context>,
    handle: vk::Sampler,
}

impl Drop for Sampler {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping sampler");

        unsafe {
            self.context.device().destroy_sampler(self.handle, None);
        }
    }
}

impl Sampler {
    pub fn new(
        context: Rc<Context>,
        min_filter: vk::Filter,
        mag_filter: vk::Filter,
        mipmap_mode: vk::SamplerMipmapMode,
    ) -> Result<Self, vk::Result> {
        unsafe {
            let sampler_create_info = vk::SamplerCreateInfo::default()
                .mag_filter(mag_filter)
                .min_filter(min_filter)
                .mipmap_mode(mipmap_mode)
                .max_lod(1.0);

            let handle = context
                .device()
                .create_sampler(&sampler_create_info, None)?;

            Ok(Self { context, handle })
        }
    }

    pub fn handle(&self) -> vk::Sampler {
        self.handle
    }
}

pub struct Fence {
    context: Rc<Context>,
    handle: vk::Fence,
}

impl Drop for Fence {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping fence");

        unsafe {
            self.context.device().destroy_fence(self.handle, None);
        }
    }
}

impl Fence {
    pub fn new(context: Rc<Context>, signaled: bool) -> Result<Self, vk::Result> {
        unsafe {
            let mut fence_create_info = vk::FenceCreateInfo::default();
            if signaled {
                fence_create_info.flags = vk::FenceCreateFlags::SIGNALED;
            }

            let handle = context.device().create_fence(&fence_create_info, None)?;

            Ok(Self { context, handle })
        }
    }

    pub fn handle(&self) -> vk::Fence {
        self.handle
    }

    pub fn wait(&self) -> Result<(), vk::Result> {
        unsafe {
            self.context
                .device()
                .wait_for_fences(&[self.handle], true, u64::MAX)
        }
    }

    pub fn reset(&self) -> Result<(), vk::Result> {
        unsafe { self.context.device().reset_fences(&[self.handle]) }
    }
}

pub struct Semaphore {
    context: Rc<Context>,
    handle: vk::Semaphore,
}

impl Drop for Semaphore {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping semaphore");

        unsafe {
            self.context.device().destroy_semaphore(self.handle, None);
        }
    }
}

impl Semaphore {
    pub fn new(context: Rc<Context>) -> Result<Self, vk::Result> {
        unsafe {
            let semaphore_create_info = vk::SemaphoreCreateInfo::default();

            let handle = context
                .device()
                .create_semaphore(&semaphore_create_info, None)?;

            Ok(Self { context, handle })
        }
    }

    pub fn handle(&self) -> vk::Semaphore {
        self.handle
    }
}

pub struct CommandBuffer {
    context: Rc<Context>,
    handle: vk::CommandBuffer,
}

impl Drop for CommandBuffer {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping command buffer");

        unsafe {
            self.context
                .device()
                .free_command_buffers(*self.context.command_pool(), &[self.handle]);
        }
    }
}

impl CommandBuffer {
    pub fn new(context: Rc<Context>) -> Result<Self, vk::Result> {
        unsafe {
            let command_buffer_allocate_info = vk::CommandBufferAllocateInfo::default()
                .command_pool(*context.command_pool())
                .command_buffer_count(1);

            let handle = *context
                .device()
                .allocate_command_buffers(&command_buffer_allocate_info)?
                .first()
                .unwrap();

            Ok(Self { context, handle })
        }
    }

    pub fn begin(&self) -> Result<&Self, vk::Result> {
        let begin_info = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);

        unsafe {
            self.context
                .device()
                .begin_command_buffer(self.handle, &begin_info)?;
        }

        Ok(self)
    }

    pub fn end(&self) -> Result<&Self, vk::Result> {
        unsafe {
            self.context.device().end_command_buffer(self.handle)?;
        }

        Ok(self)
    }

    pub fn handle(&self) -> vk::CommandBuffer {
        self.handle
    }
}

pub struct ShaderModule {
    context: Rc<Context>,
    handle: vk::ShaderModule,
    shader_kind: shaderc::ShaderKind,
}

impl Drop for ShaderModule {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping shader module");

        unsafe {
            self.context
                .device()
                .destroy_shader_module(self.handle, None);
        }
    }
}

impl ShaderModule {
    pub fn new(
        context: Rc<Context>,
        shader_kind: shaderc::ShaderKind,
        path: PathBuf,
    ) -> Result<Self, vk::Result> {
        unsafe {
            let mut file = File::open(path.clone()).unwrap_or_else(|_| {
                panic!("failed to open file at {}", path.clone().to_str().unwrap())
            });
            let mut file_string = String::new();
            file.read_to_string(&mut file_string).unwrap();

            let compiler_artifact = context
                .compiler()
                .compile_into_spirv(&file_string, shader_kind, "", "main", None)
                .unwrap();

            let shader_module_create_info =
                vk::ShaderModuleCreateInfo::default().code(compiler_artifact.as_binary());

            let handle = context
                .device()
                .create_shader_module(&shader_module_create_info, None)?;

            Ok(Self {
                context,
                handle,
                shader_kind,
            })
        }
    }

    pub fn make_shader_stage(&self) -> vk::PipelineShaderStageCreateInfo<'_> {
        vk::PipelineShaderStageCreateInfo::default()
            .stage(match self.shader_kind {
                shaderc::ShaderKind::Vertex => vk::ShaderStageFlags::VERTEX,
                shaderc::ShaderKind::Fragment => vk::ShaderStageFlags::FRAGMENT,
                shaderc::ShaderKind::Compute => vk::ShaderStageFlags::COMPUTE,
                _ => todo!(),
            })
            .module(self.handle)
            .name(c"main")
    }
}

pub struct GraphicsPipeline {
    context: Rc<Context>,
    pipeline_layout: vk::PipelineLayout,
    handle: vk::Pipeline,
}

impl Drop for GraphicsPipeline {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping graphics pipeline");

        unsafe {
            self.context.device().destroy_pipeline(self.handle, None);
            self.context
                .device()
                .destroy_pipeline_layout(self.pipeline_layout, None);
        }
    }
}

impl GraphicsPipeline {
    pub fn builder(context: Rc<Context>) -> GraphicsPipelineBuilder {
        GraphicsPipelineBuilder::new(context)
    }
    /// creates a graphics pipeline which contains
    /// a single push constant for a single device address in the vertex stage
    /// and has a triangle assembly
    /// with depth test and depth write enabled
    /// and scissor + viewport dynamic state
    /// and dynamic rendering enabled
    pub fn basic(
        context: Rc<Context>,
        shader_modules: &[Rc<ShaderModule>],
        descriptor_set_layouts: &[vk::DescriptorSetLayout],
        color_attachment_formats: &[vk::Format],
        depth_attachment_format: vk::Format,
    ) -> Result<Self, vk::Result> {
        unsafe {
            let push_constant_ranges = [vk::PushConstantRange::default()
                .stage_flags(vk::ShaderStageFlags::VERTEX)
                .size(size_of::<vk::DeviceAddress>() as u32)];

            let pipeline_layout_create_info = if descriptor_set_layouts.is_empty() {
                vk::PipelineLayoutCreateInfo::default().push_constant_ranges(&push_constant_ranges)
            } else {
                vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(descriptor_set_layouts)
                    .push_constant_ranges(&push_constant_ranges)
            };

            let pipeline_layout = context
                .device()
                .create_pipeline_layout(&pipeline_layout_create_info, None)?;

            let vertex_input_state = vk::PipelineVertexInputStateCreateInfo::default();

            let input_assembly_state = vk::PipelineInputAssemblyStateCreateInfo::default()
                .topology(vk::PrimitiveTopology::TRIANGLE_LIST);

            let shader_stages = shader_modules
                .iter()
                .map(|shader_module| shader_module.make_shader_stage())
                .collect::<Vec<vk::PipelineShaderStageCreateInfo>>();

            let viewport_state = vk::PipelineViewportStateCreateInfo::default()
                .viewport_count(1)
                .scissor_count(1);

            let dynamic_states = [vk::DynamicState::SCISSOR, vk::DynamicState::VIEWPORT];

            let dynamic_state =
                vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);

            let depth_stencil_state = vk::PipelineDepthStencilStateCreateInfo::default()
                .depth_test_enable(true)
                .depth_write_enable(true)
                .depth_compare_op(vk::CompareOp::LESS_OR_EQUAL);

            let mut rendering = vk::PipelineRenderingCreateInfo::default()
                .color_attachment_formats(color_attachment_formats)
                .depth_attachment_format(depth_attachment_format);

            let color_blend_attachment_states = [vk::PipelineColorBlendAttachmentState::default()
                .color_write_mask(vk::ColorComponentFlags::RGBA)];

            let color_blend_state = vk::PipelineColorBlendStateCreateInfo::default()
                .attachments(&color_blend_attachment_states);

            let rasterization_state = vk::PipelineRasterizationStateCreateInfo::default()
                .line_width(1.0)
                .cull_mode(vk::CullModeFlags::BACK)
                .front_face(vk::FrontFace::COUNTER_CLOCKWISE);

            let multisample_state = vk::PipelineMultisampleStateCreateInfo::default()
                .rasterization_samples(vk::SampleCountFlags::TYPE_1);

            let graphics_pipeline_create_infos = [vk::GraphicsPipelineCreateInfo::default()
                .stages(&shader_stages)
                .vertex_input_state(&vertex_input_state)
                .input_assembly_state(&input_assembly_state)
                .viewport_state(&viewport_state)
                .rasterization_state(&rasterization_state)
                .multisample_state(&multisample_state)
                .depth_stencil_state(&depth_stencil_state)
                .color_blend_state(&color_blend_state)
                .dynamic_state(&dynamic_state)
                .layout(pipeline_layout)
                .push_next(&mut rendering)];

            let handle = *context
                .device()
                .create_graphics_pipelines(
                    vk::PipelineCache::null(),
                    &graphics_pipeline_create_infos,
                    None,
                )
                .map_err(|(_, result)| result)?
                .first()
                .unwrap();

            Ok(Self {
                context,
                pipeline_layout,
                handle,
            })
        }
    }

    pub fn handle(&self) -> vk::Pipeline {
        self.handle
    }

    pub fn layout(&self) -> &vk::PipelineLayout {
        &self.pipeline_layout
    }
}

pub struct GraphicsPipelineBuilder {
    context: Rc<Context>,
    push_constant_ranges: Vec<vk::PushConstantRange>,
    descriptor_set_layouts: Vec<vk::DescriptorSetLayout>,
    shader_modules: Vec<ShaderModule>,
    dynamic_states: Vec<vk::DynamicState>,
    viewport_count: Option<u32>,
    scissor_count: Option<u32>,
    depth_test_enable: Option<bool>,
    depth_write_enable: Option<bool>,
    depth_compare_op: Option<vk::CompareOp>,
    color_attachment_formats: Vec<vk::Format>,
    depth_attachment_format: Option<vk::Format>,
    line_width: Option<f32>,
    cull_mode: Option<vk::CullModeFlags>,
    front_face: Option<vk::FrontFace>,
}

impl GraphicsPipelineBuilder {
    fn new(context: Rc<Context>) -> Self {
        Self {
            context,
            push_constant_ranges: Vec::new(),
            descriptor_set_layouts: Vec::new(),
            shader_modules: Vec::new(),
            dynamic_states: Vec::new(),
            viewport_count: None,
            scissor_count: None,
            depth_test_enable: None,
            depth_write_enable: None,
            depth_compare_op: None,
            color_attachment_formats: Vec::new(),
            depth_attachment_format: None,
            line_width: None,
            cull_mode: None,
            front_face: None,
        }
    }

    pub fn with_push_constant_ranges(
        &mut self,
        push_constant_ranges: Vec<vk::PushConstantRange>,
    ) -> &mut Self {
        self.push_constant_ranges = push_constant_ranges;

        self
    }

    pub fn with_image_descriptor_sets(
        &mut self,
        descriptor_sets: Vec<&Rc<ImageDescriptorSet>>,
    ) -> &mut Self {
        self.descriptor_set_layouts = descriptor_sets.iter().map(|&set| set.layout()).collect();

        self
    }

    pub fn with_shader_modules(&mut self, shader_modules: Vec<ShaderModule>) -> &mut Self {
        self.shader_modules = shader_modules;

        self
    }

    pub fn with_viewport_count(&mut self, viewport_count: u32) -> &mut Self {
        self.viewport_count = Some(viewport_count);

        self
    }

    pub fn with_scissor_count(&mut self, scissor_count: u32) -> &mut Self {
        self.scissor_count = Some(scissor_count);

        self
    }

    pub fn with_color_attachment_formats(&mut self, formats: Vec<vk::Format>) -> &mut Self {
        self.color_attachment_formats = formats;

        self
    }

    pub fn with_depth_attachment_format(&mut self, format: vk::Format) -> &mut Self {
        self.depth_attachment_format = Some(format);

        self
    }

    pub fn with_dynamic_states(&mut self, dynamic_states: Vec<vk::DynamicState>) -> &mut Self {
        self.dynamic_states = dynamic_states;

        self
    }

    pub fn with_depth_state(
        &mut self,
        test_enable: bool,
        write_enable: bool,
        compare_op: vk::CompareOp,
    ) -> &mut Self {
        self.depth_test_enable = Some(test_enable);
        self.depth_write_enable = Some(write_enable);
        self.depth_compare_op = Some(compare_op);

        self
    }

    pub fn with_line_width(&mut self, line_width: f32) -> &mut Self {
        self.line_width = Some(line_width);

        self
    }

    pub fn with_cull_mode(&mut self, cull_mode: vk::CullModeFlags) -> &mut Self {
        self.cull_mode = Some(cull_mode);

        self
    }

    pub fn with_front_face(&mut self, front_face: vk::FrontFace) -> &mut Self {
        self.front_face = Some(front_face);

        self
    }

    pub fn build(&self) -> Result<GraphicsPipeline, vk::Result> {
        unsafe {
            let mut pipeline_layout_create_info = vk::PipelineLayoutCreateInfo::default();
            if !self.push_constant_ranges.is_empty() {
                pipeline_layout_create_info =
                    pipeline_layout_create_info.push_constant_ranges(&self.push_constant_ranges);
            }

            if !self.descriptor_set_layouts.is_empty() {
                pipeline_layout_create_info =
                    pipeline_layout_create_info.set_layouts(&self.descriptor_set_layouts);
            }

            let pipeline_layout = self
                .context
                .device()
                .create_pipeline_layout(&pipeline_layout_create_info, None)?;

            let vertex_input_state = vk::PipelineVertexInputStateCreateInfo::default();

            let input_assembly_state = vk::PipelineInputAssemblyStateCreateInfo::default()
                .topology(vk::PrimitiveTopology::TRIANGLE_LIST);

            let shader_stages = self
                .shader_modules
                .iter()
                .map(|shader_module| shader_module.make_shader_stage())
                .collect::<Vec<vk::PipelineShaderStageCreateInfo>>();

            let viewport_state = vk::PipelineViewportStateCreateInfo::default()
                .viewport_count(self.viewport_count.unwrap_or_default())
                .scissor_count(self.scissor_count.unwrap_or_default());

            let mut dynamic_state = vk::PipelineDynamicStateCreateInfo::default();
            if !self.dynamic_states.is_empty() {
                dynamic_state = dynamic_state.dynamic_states(&self.dynamic_states);
            }

            let depth_stencil_state = vk::PipelineDepthStencilStateCreateInfo::default()
                .depth_test_enable(self.depth_test_enable.unwrap_or_default())
                .depth_write_enable(self.depth_write_enable.unwrap_or_default())
                .depth_compare_op(self.depth_compare_op.unwrap_or_default());

            let mut rendering = vk::PipelineRenderingCreateInfo::default()
                .depth_attachment_format(self.depth_attachment_format.unwrap_or_default());

            if !self.color_attachment_formats.is_empty() {
                rendering = rendering.color_attachment_formats(&self.color_attachment_formats);
            }

            let color_blend_attachment_states = self
                .color_attachment_formats
                .iter()
                .map(|_| {
                    vk::PipelineColorBlendAttachmentState::default()
                        .color_write_mask(vk::ColorComponentFlags::RGBA)
                })
                .collect::<Vec<vk::PipelineColorBlendAttachmentState>>();

            let mut color_blend_state = vk::PipelineColorBlendStateCreateInfo::default();
            if !color_blend_attachment_states.is_empty() {
                color_blend_state = color_blend_state.attachments(&color_blend_attachment_states);
            }

            let rasterization_state = vk::PipelineRasterizationStateCreateInfo::default()
                .line_width(self.line_width.unwrap_or_default())
                .cull_mode(self.cull_mode.unwrap_or_default())
                .front_face(self.front_face.unwrap_or_default());

            let multisample_state = vk::PipelineMultisampleStateCreateInfo::default()
                .rasterization_samples(vk::SampleCountFlags::TYPE_1);

            let graphics_pipeline_create_infos = [vk::GraphicsPipelineCreateInfo::default()
                .stages(&shader_stages)
                .vertex_input_state(&vertex_input_state)
                .input_assembly_state(&input_assembly_state)
                .viewport_state(&viewport_state)
                .rasterization_state(&rasterization_state)
                .multisample_state(&multisample_state)
                .depth_stencil_state(&depth_stencil_state)
                .color_blend_state(&color_blend_state)
                .dynamic_state(&dynamic_state)
                .layout(pipeline_layout)
                .push_next(&mut rendering)];

            let handle = *self
                .context
                .device()
                .create_graphics_pipelines(
                    vk::PipelineCache::null(),
                    &graphics_pipeline_create_infos,
                    None,
                )
                .map_err(|(_, result)| result)?
                .first()
                .unwrap();

            Ok(GraphicsPipeline {
                context: self.context.clone(),
                pipeline_layout,
                handle,
            })
        }
    }
}

pub struct ImageDescriptorInfo {
    index: u32,
    image_view: Rc<ImageView>,
    sampler: Rc<Sampler>,
}

impl ImageDescriptorInfo {
    pub fn new(index: u32, image_view: Rc<ImageView>, sampler: Rc<Sampler>) -> Self {
        Self {
            index,
            image_view,
            sampler,
        }
    }

    pub fn image_view(&self) -> &Rc<ImageView> {
        &self.image_view
    }

    pub fn sampler(&self) -> &Rc<Sampler> {
        &self.sampler
    }

    pub fn index(&self) -> u32 {
        self.index
    }
}

pub struct ImageDescriptorSet {
    context: Rc<Context>,
    handle: vk::DescriptorSet,
    layout: vk::DescriptorSetLayout,
    descriptors: HashMap<String, ImageDescriptorInfo>,
}

impl Drop for ImageDescriptorSet {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping image descriptor set");

        unsafe {
            self.context
                .device()
                .destroy_descriptor_set_layout(self.layout, None);
        }
    }
}

impl ImageDescriptorSet {
    pub fn builder(context: Rc<Context>) -> ImageDescriptorSetBuilder {
        ImageDescriptorSetBuilder::new(context)
    }

    pub fn handle(&self) -> vk::DescriptorSet {
        self.handle
    }

    pub fn layout(&self) -> vk::DescriptorSetLayout {
        self.layout.clone()
    }

    pub fn get_info(&self, name: &str) -> Option<&ImageDescriptorInfo> {
        self.descriptors.get(name)
    }
}

pub struct ImageDescriptorSetBuilder {
    context: Rc<Context>,
    image_views: Vec<(String, Rc<ImageView>)>,
}

impl ImageDescriptorSetBuilder {
    fn new(context: Rc<Context>) -> Self {
        Self {
            context,
            image_views: Vec::new(),
        }
    }

    pub fn add_image(&mut self, name: &str, image: &Rc<Image>) -> &mut Self {
        self.image_views.push((
            String::from(name),
            Rc::new(ImageView::new(self.context.clone(), image).unwrap()),
        ));

        self
    }

    pub fn build(&self) -> Result<ImageDescriptorSet, vk::Result> {
        unsafe {
            let descriptor_binding_flags = [vk::DescriptorBindingFlags::VARIABLE_DESCRIPTOR_COUNT];

            let mut layout_binding_flags_create_info =
                vk::DescriptorSetLayoutBindingFlagsCreateInfo::default()
                    .binding_flags(&descriptor_binding_flags);

            let layout_bindings = [vk::DescriptorSetLayoutBinding::default()
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .descriptor_count(self.image_views.len() as u32)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT)];

            let descriptor_set_layout_create_info = vk::DescriptorSetLayoutCreateInfo::default()
                .bindings(&layout_bindings)
                .push_next(&mut layout_binding_flags_create_info);

            let layouts = [self
                .context
                .device()
                .create_descriptor_set_layout(&descriptor_set_layout_create_info, None)?];

            let descriptor_counts = [self.image_views.len() as u32];

            let mut variable_descriptor_count_allocate_info =
                vk::DescriptorSetVariableDescriptorCountAllocateInfo::default()
                    .descriptor_counts(&descriptor_counts);

            let descriptor_set_allocate_info = vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(*self.context.descriptor_pool())
                .set_layouts(&layouts)
                .push_next(&mut variable_descriptor_count_allocate_info);

            let handle = *self
                .context
                .device()
                .allocate_descriptor_sets(&descriptor_set_allocate_info)?
                .first()
                .unwrap();

            let mut descriptors = Vec::new();
            let mut descriptor_infos = HashMap::new();

            for (index, (name, image_view)) in self.image_views.iter().enumerate() {
                let descriptor_info = ImageDescriptorInfo::new(
                    index as u32,
                    image_view.clone(),
                    Rc::new(Sampler::new(
                        self.context.clone(),
                        vk::Filter::NEAREST,
                        vk::Filter::NEAREST,
                        vk::SamplerMipmapMode::LINEAR,
                    )?),
                );

                descriptors.push(
                    vk::DescriptorImageInfo::default()
                        .image_view(descriptor_info.image_view.handle())
                        .sampler(descriptor_info.sampler.handle())
                        .image_layout(vk::ImageLayout::GENERAL),
                );

                descriptor_infos.insert(String::from(name), descriptor_info);
            }

            let write_descriptor_sets = [vk::WriteDescriptorSet::default()
                .dst_set(handle)
                .dst_binding(0)
                .descriptor_count(descriptors.len() as u32)
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .image_info(&descriptors)];

            self.context
                .device()
                .update_descriptor_sets(&write_descriptor_sets, &[]);

            Ok(ImageDescriptorSet {
                context: self.context.clone(),
                layout: layouts[0],
                handle,
                descriptors: descriptor_infos,
            })
        }
    }
}

macro_rules! default_usages {
    () => {
        vk::BufferUsageFlags::TRANSFER_SRC
            | vk::BufferUsageFlags::TRANSFER_DST
            | vk::BufferUsageFlags::UNIFORM_BUFFER
            | vk::BufferUsageFlags::STORAGE_BUFFER
            | vk::BufferUsageFlags::INDEX_BUFFER
            | vk::BufferUsageFlags::VERTEX_BUFFER
            | vk::BufferUsageFlags::SHADER_DEVICE_ADDRESS
    };
}

pub struct Buffer<T> {
    phantom: PhantomData<T>,
    context: Rc<Context>,
    allocation: vk_mem::Allocation,
    handle: vk::Buffer,
    buffer_size: usize,
    element_count: usize,
    device_address: vk::DeviceAddress,
}

impl<T> Drop for Buffer<T> {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping buffer");

        unsafe {
            self.context
                .allocator()
                .destroy_buffer(self.handle, &mut self.allocation);
        }
    }
}

impl<T> Buffer<T> {
    pub fn sized(context: Rc<Context>, element_count: usize) -> Result<Self, vk::Result> {
        unsafe {
            let buffer_size = size_of::<T>() * element_count;

            let buffer_create_info = vk::BufferCreateInfo::default()
                .size(buffer_size as u64)
                .usage(default_usages!());

            let buffer_allocation_info = vk_mem::AllocationCreateInfo {
                flags: vk_mem::AllocationCreateFlags::HOST_ACCESS_SEQUENTIAL_WRITE
                    | vk_mem::AllocationCreateFlags::HOST_ACCESS_ALLOW_TRANSFER_INSTEAD
                    | vk_mem::AllocationCreateFlags::DEDICATED_MEMORY,
                usage: vk_mem::MemoryUsage::Auto,
                ..Default::default()
            };

            let (handle, allocation) = context
                .allocator()
                .create_buffer(&buffer_create_info, &buffer_allocation_info)?;

            let device_address_info = vk::BufferDeviceAddressInfo::default().buffer(handle);

            let device_address = context
                .device()
                .get_buffer_device_address(&device_address_info);

            Ok(Self {
                phantom: PhantomData,
                context,
                handle,
                allocation,
                buffer_size,
                element_count,
                device_address,
            })
        }
    }

    pub fn from_slice(context: Rc<Context>, slice: &[T]) -> Result<Self, vk::Result> {
        unsafe {
            let buffer_size = size_of_val(slice);

            let buffer_create_info = vk::BufferCreateInfo::default()
                .size(buffer_size as u64)
                .usage(default_usages!());

            let buffer_allocation_info = vk_mem::AllocationCreateInfo {
                flags: vk_mem::AllocationCreateFlags::HOST_ACCESS_SEQUENTIAL_WRITE
                    | vk_mem::AllocationCreateFlags::HOST_ACCESS_ALLOW_TRANSFER_INSTEAD
                    | vk_mem::AllocationCreateFlags::DEDICATED_MEMORY,
                usage: vk_mem::MemoryUsage::Auto,
                ..Default::default()
            };

            let (handle, allocation) = context
                .allocator()
                .create_buffer(&buffer_create_info, &buffer_allocation_info)?;

            let device_address_info = vk::BufferDeviceAddressInfo::default().buffer(handle);

            let device_address = context
                .device()
                .get_buffer_device_address(&device_address_info);

            let buffer = Self {
                phantom: PhantomData,
                context,
                allocation,
                handle,
                buffer_size,
                element_count: slice.len(),
                device_address,
            };

            buffer.update(0, slice);
            Ok(buffer)
        }
    }

    pub fn mapped_from_slice(context: Rc<Context>, slice: &[T]) -> Result<Self, vk::Result> {
        unsafe {
            let buffer_size = size_of_val(slice);

            let buffer_create_info = vk::BufferCreateInfo::default()
                .size(buffer_size as u64)
                .usage(default_usages!());

            let buffer_allocation_info = vk_mem::AllocationCreateInfo {
                flags: vk_mem::AllocationCreateFlags::HOST_ACCESS_SEQUENTIAL_WRITE
                    | vk_mem::AllocationCreateFlags::HOST_ACCESS_ALLOW_TRANSFER_INSTEAD
                    | vk_mem::AllocationCreateFlags::MAPPED,
                usage: vk_mem::MemoryUsage::Auto,
                ..Default::default()
            };

            let (handle, allocation) = context
                .allocator()
                .create_buffer(&buffer_create_info, &buffer_allocation_info)?;

            let allocation_info = context.allocator().get_allocation_info(&allocation);

            allocation_info
                .mapped_data
                .copy_from_nonoverlapping(slice.as_ptr() as *const c_void, buffer_size);

            let device_address_info = vk::BufferDeviceAddressInfo::default().buffer(handle);

            let device_address = context
                .device()
                .get_buffer_device_address(&device_address_info);

            Ok(Self {
                phantom: PhantomData,
                context,
                handle,
                allocation,
                buffer_size,
                element_count: slice.len(),
                device_address,
            })
        }
    }

    pub fn update(&self, element_offset: usize, data: &[T]) {
        let data_size = size_of_val(data);
        let data_offset = size_of::<T>() * element_offset;

        if data_offset + data_size < self.buffer_size {
            println!("[warn] update(): offset and size exceeds the buffer size");
            return;
        }

        let fence = Fence::new(self.context.clone(), false).unwrap();

        let command_buffer = CommandBuffer::new(self.context.clone()).unwrap();

        command_buffer.begin().unwrap();

        let temp_buffer = Buffer::mapped_from_slice(self.context.clone(), data).unwrap();

        let buffer_copy_regions = [vk::BufferCopy::default()
            .src_offset(0)
            .dst_offset(data_offset as u64)
            .size(data_size as u64)];

        unsafe {
            self.context.device().cmd_copy_buffer(
                command_buffer.handle(),
                temp_buffer.handle,
                self.handle,
                &buffer_copy_regions,
            );
        }

        command_buffer.end().unwrap();

        let command_buffers = [command_buffer.handle()];

        let submits = [vk::SubmitInfo::default().command_buffers(&command_buffers)];

        unsafe {
            self.context
                .device()
                .queue_submit(
                    self.context.graphics_queue().handle(),
                    &submits,
                    fence.handle(),
                )
                .unwrap();

            self.context
                .device()
                .wait_for_fences(&[fence.handle()], true, u64::MAX)
                .unwrap();
        }
    }

    pub fn handle(&self) -> vk::Buffer {
        self.handle
    }

    pub fn element_count(&self) -> usize {
        self.element_count
    }

    pub fn size(&self) -> usize {
        self.buffer_size
    }

    pub fn device_address(&self) -> vk::DeviceAddress {
        self.device_address
    }

    pub fn buffer_range(&self) -> std::ops::RangeInclusive<u64> {
        self.device_address..=(self.device_address + self.buffer_size as u64)
    }
}

pub struct Instance {
    handle: ash::Instance,
}

impl Drop for Instance {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping instance");

        unsafe {
            self.handle.destroy_instance(None);
        }
    }
}

impl Instance {
    pub fn new(
        entry: &ash::Entry,
        instance_create_info: &vk::InstanceCreateInfo,
    ) -> Result<Self, vk::Result> {
        unsafe {
            let handle = entry.create_instance(instance_create_info, None)?;

            Ok(Self { handle })
        }
    }

    pub fn handle(&self) -> ash::Instance {
        self.handle.clone()
    }
}

pub struct Device {
    handle: ash::Device,
}

impl Drop for Device {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping device");

        unsafe {
            self.handle.destroy_device(None);
        }
    }
}

impl Device {
    pub fn new(
        instance: &Instance,
        physical_device: &vk::PhysicalDevice,
        device_create_info: &vk::DeviceCreateInfo,
    ) -> Result<Self, vk::Result> {
        unsafe {
            let handle =
                instance
                    .handle()
                    .create_device(*physical_device, device_create_info, None)?;

            Ok(Self { handle })
        }
    }

    pub fn handle(&self) -> ash::Device {
        self.handle.clone()
    }
}

pub fn image_usage_from_format(format: vk::Format) -> vk::ImageUsageFlags {
    match format {
        vk::Format::D32_SFLOAT
        | vk::Format::D16_UNORM
        | vk::Format::D32_SFLOAT_S8_UINT
        | vk::Format::D16_UNORM_S8_UINT => vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT,
        _ => vk::ImageUsageFlags::COLOR_ATTACHMENT,
    }
}

pub fn aspect_mask_from_format(format: vk::Format) -> vk::ImageAspectFlags {
    match format {
        vk::Format::D32_SFLOAT_S8_UINT | vk::Format::D16_UNORM_S8_UINT => {
            vk::ImageAspectFlags::DEPTH | vk::ImageAspectFlags::STENCIL
        }
        vk::Format::D32_SFLOAT | vk::Format::D16_UNORM => vk::ImageAspectFlags::DEPTH,
        vk::Format::S8_UINT => vk::ImageAspectFlags::STENCIL,
        _ => vk::ImageAspectFlags::COLOR,
    }
}

pub fn general_memory_barrier<'a>() -> vk::MemoryBarrier2<'a> {
    vk::MemoryBarrier2::default()
        .src_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
        .src_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
        .dst_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
        .dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
}

pub fn general_image_memory_barrier<'a>(
    image: &Image,
    old_layout: vk::ImageLayout,
    new_layout: vk::ImageLayout,
) -> vk::ImageMemoryBarrier2<'a> {
    vk::ImageMemoryBarrier2::default()
        .src_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
        .src_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
        .dst_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
        .dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
        .image(image.handle)
        .old_layout(old_layout)
        .new_layout(new_layout)
        .subresource_range(
            vk::ImageSubresourceRange::default()
                .level_count(image.mip_levels)
                .layer_count(image.layer_count)
                .aspect_mask(aspect_mask_from_format(image.format)),
        )
}

pub fn general_buffer_memory_barrier<'a, T>(
    buffer: &Buffer<T>,
    queue_family_index: u32,
    offset: usize,
    size: usize,
) -> vk::BufferMemoryBarrier2<'a> {
    vk::BufferMemoryBarrier2::default()
        .src_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
        .src_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
        .dst_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
        .dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
        .buffer(buffer.handle)
        .src_queue_family_index(queue_family_index)
        .dst_queue_family_index(queue_family_index)
        .offset(offset as u64)
        .size(size as u64)
}
