use std::sync::Arc;

use ash::vk;
use vk_mem::Alloc;

use crate::rendering::{Context, vulkan::CommandBuffer};

pub struct Image {
    context: Option<Arc<Context>>,
    allocation: Option<vk_mem::Allocation>,
    handle: vk::Image,
    format: vk::Format,
    usage: vk::ImageUsageFlags,
    mip_levels: u32,
    layer_count: u32,
}

impl Drop for Image {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping image");

        unsafe {
            if let Some(context) = &self.context
                && let Some(mut allocation) = self.allocation
            {
                context
                    .allocator()
                    .destroy_image(self.handle, &mut allocation);
            }
        }
    }
}

impl Image {
    pub fn new(
        context: Arc<Context>,
        format: vk::Format,
        width: u32,
        height: u32,
    ) -> Result<Arc<Self>, vk::Result> {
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

            let command_buffer = CommandBuffer::new(context.clone())?;

            let command_buffer_begin_infos = [vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT)];

            Ok(Arc::new(Self {
                context: Some(context),
                allocation: Some(allocation),
                handle,
                format,
                usage,
                mip_levels: 1,
                layer_count: 1,
            }))
        }
    }

    pub fn from_handle(handle: vk::Image, format: vk::Format) -> Arc<Self> {
        Arc::new(Self {
            context: None,
            allocation: None,
            handle,
            format,
            usage: image_usage_from_format(format)
                | vk::ImageUsageFlags::TRANSFER_SRC
                | vk::ImageUsageFlags::TRANSFER_DST
                | vk::ImageUsageFlags::SAMPLED,
            mip_levels: 1,
            layer_count: 1,
        })
    }

    pub fn handle(&self) -> &vk::Image {
        &self.handle
    }

    pub fn format(&self) -> vk::Format {
        self.format
    }

    pub fn usage(&self) -> vk::ImageUsageFlags {
        self.usage
    }

    pub fn mip_levels(&self) -> u32 {
        self.mip_levels
    }

    pub fn layer_count(&self) -> u32 {
        self.layer_count
    }
}

fn image_usage_from_format(format: vk::Format) -> vk::ImageUsageFlags {
    match format {
        vk::Format::D32_SFLOAT
        | vk::Format::D16_UNORM
        | vk::Format::D32_SFLOAT_S8_UINT
        | vk::Format::D16_UNORM_S8_UINT => vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT,
        _ => vk::ImageUsageFlags::COLOR_ATTACHMENT,
    }
}
