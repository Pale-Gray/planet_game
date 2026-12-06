use std::sync::Arc;

use ash::vk;
use vk_mem::Alloc;

pub struct Image {
    device: Arc<ash::Device>,
    allocator: Arc<vk_mem::Allocator>,
    handle: vk::Image,
    allocation: Option<vk_mem::Allocation>,
    format: vk::Format,
    level_count: u32,
    layer_count: u32,
    // TODO: maybe just put in the create info in here?
}

impl Drop for Image {
    fn drop(&mut self) {
        unsafe {
            if let Some(mut allocation) = self.allocation {
                self.allocator.destroy_image(self.handle, &mut allocation);
            }
        }
    }
}

impl Image {
    pub fn new(device: Arc<ash::Device>, allocator: Arc<vk_mem::Allocator>, width: u32, height: u32, depth: u32, format: vk::Format) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let image_create_info = vk::ImageCreateInfo::default()
            .image_type(if depth > 1 { 
                vk::ImageType::TYPE_3D 
            } else { 
                vk::ImageType::TYPE_2D 
            })
            .format(format)
            .extent(vk::Extent3D::default()
                .width(width)
                .height(height)
                .depth(depth))
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(
                vk::ImageUsageFlags::TRANSFER_SRC |
                vk::ImageUsageFlags::TRANSFER_DST |
                vk::ImageUsageFlags::SAMPLED |
                image_usage_from_format(&format)
            )
            .initial_layout(vk::ImageLayout::UNDEFINED);
        
            let allocation_create_info = vk_mem::AllocationCreateInfo {
                flags: vk_mem::AllocationCreateFlags::DEDICATED_MEMORY,
                usage: vk_mem::MemoryUsage::Auto,
                ..Default::default()
            };
            
            let (handle, allocation) = allocator.create_image(&image_create_info, &allocation_create_info)?;
            
            Ok(Arc::new(Self {
                device,
                allocator,
                handle,
                allocation: Some(allocation),
                format,
                level_count: 1,
                layer_count: 1,
            }))
        }
    }

    pub fn from_handle(device: Arc<ash::Device>, allocator: Arc<vk_mem::Allocator>, handle: vk::Image, format: vk::Format) -> Arc<Self> {
        Arc::new(Self{
            device,
            allocator,
            handle,
            allocation: None,
            format,
            level_count: 1,
            layer_count: 1,
        })
    }
    
    pub fn handle(&self) -> &vk::Image {
        &self.handle
    }
    
    pub fn format(&self) -> &vk::Format {
        &self.format
    }
    
    pub fn level_count(&self) -> u32 {
        self.level_count
    }
    
    pub fn layer_count(&self) -> u32 {
        self.layer_count
    }
}

fn image_usage_from_format(format: &vk::Format) -> vk::ImageUsageFlags {
    match *format {
        vk::Format::D32_SFLOAT |
        vk::Format::D16_UNORM |
        vk::Format::D32_SFLOAT_S8_UINT |
        vk::Format::D16_UNORM_S8_UINT |
        vk::Format::S8_UINT => vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT,
        _ => vk::ImageUsageFlags::COLOR_ATTACHMENT,
    }
}
