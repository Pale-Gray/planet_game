use std::sync::Arc;

use ash::vk;

use crate::rendering::{Context, vulkan::Image};

pub enum AttachmentKind {
    Color,
    Depth,
    Stencil,
}

pub struct ImageView {
    context: Arc<Context>,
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
    pub fn new(context: Arc<Context>, image: &Arc<Image>) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let subresource_range = vk::ImageSubresourceRange::default()
                .aspect_mask(aspect_mask_from_format(image.format()))
                .level_count(image.mip_levels())
                .layer_count(image.layer_count());

            let image_view_create_info = vk::ImageViewCreateInfo::default()
                .image(*image.handle())
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(image.format())
                .subresource_range(subresource_range);

            let handle = context
                .device()
                .create_image_view(&image_view_create_info, None)?;

            Ok(Arc::new(Self {
                context,
                handle,
                format: image.format(),
                subresource_range,
            }))
        }
    }

    pub fn handle(&self) -> &vk::ImageView {
        &self.handle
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
