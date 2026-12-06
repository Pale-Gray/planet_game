use std::sync::Arc;

use ash::vk;

use crate::rendering::vulkan::Image;

pub struct ImageView {
    device: Arc<ash::Device>,
    handle: vk::ImageView,
    aspect_mask: vk::ImageAspectFlags,
    image: Arc<Image>,
}

impl Drop for ImageView {
    fn drop(&mut self) {
        unsafe {
            self.device.destroy_image_view(self.handle, None);
        }
    }
}

impl ImageView {
    pub fn new(image: Arc<Image>, device: Arc<ash::Device>) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let aspect_mask = aspect_mask_from_format(image.format());
            
            let image_view_create_info = vk::ImageViewCreateInfo::default()
                .image(*image.handle())
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(*image.format())
                .subresource_range(vk::ImageSubresourceRange::default()
                    .aspect_mask(aspect_mask)
                    .level_count(image.level_count())
                    .layer_count(image.layer_count()));
            
            let handle = device.create_image_view(&image_view_create_info, None)?;
            
            Ok(Arc::new(Self {
                device,
                handle,
                aspect_mask,
                image,
            }))
        }
    }
}

fn aspect_mask_from_format(format: &vk::Format) -> vk::ImageAspectFlags {
    match *format {
        vk::Format::D32_SFLOAT | vk::Format::D16_UNORM => vk::ImageAspectFlags::DEPTH,
        vk::Format::D32_SFLOAT_S8_UINT | vk::Format::D16_UNORM_S8_UINT => vk::ImageAspectFlags::DEPTH | vk::ImageAspectFlags::STENCIL,
        vk::Format::S8_UINT => vk::ImageAspectFlags::STENCIL,
        _ => vk::ImageAspectFlags::COLOR,
    }
}
