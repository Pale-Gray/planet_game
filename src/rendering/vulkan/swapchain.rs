use std::sync::Arc;

use ash::{khr, vk};
use winit::window::Window;

use crate::rendering::{Context, vulkan::{Image, ImageView}};

pub struct Swapchain {
    swapchain_device: khr::swapchain::Device,
    handle: vk::SwapchainKHR,
    format: vk::Format,
    images: Vec<Arc<Image>>,
    image_views: Vec<Arc<ImageView>>,
}

impl Drop for Swapchain {
    fn drop(&mut self) {
        unsafe {
            self.swapchain_device.destroy_swapchain(self.handle, None);
        }
    }
}

impl Swapchain {
    pub fn new(window: Arc<Window>, entry: Arc<ash::Entry>, instance: Arc<ash::Instance>, device: Arc<ash::Device>, allocator: Arc<vk_mem::Allocator>, physical_device: Arc<vk::PhysicalDevice>, surface: Arc<vk::SurfaceKHR>) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let surface_instance = khr::surface::Instance::new(&entry, &instance);
        
            let surface_capabilities = surface_instance.get_physical_device_surface_capabilities(*physical_device, *surface)?;
            
            let swapchain_extent = vk::Extent2D::default()
                .width(window.inner_size().width)
                .height(window.inner_size().height);
            
            let format = vk::Format::R8G8B8A8_SRGB;
            
            let swapchain_create_info = vk::SwapchainCreateInfoKHR::default()
                .surface(*surface)
                .min_image_count(surface_capabilities.min_image_count)
                .image_format(format)
                .image_color_space(vk::ColorSpaceKHR::SRGB_NONLINEAR)
                .image_extent(vk::Extent2D::default()
                    .width(swapchain_extent.width)
                    .height(swapchain_extent.height))
                .image_array_layers(1)
                .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
                .pre_transform(vk::SurfaceTransformFlagsKHR::IDENTITY)
                .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
                .present_mode(vk::PresentModeKHR::FIFO);
            
            let swapchain_device = khr::swapchain::Device::new(&instance, &device);
            let handle = swapchain_device.create_swapchain(&swapchain_create_info, None)?;
            
            let images = swapchain_device.get_swapchain_images(handle)?.iter().map(|&handle| Image::from_handle(device.clone(), allocator.clone(), handle, format)).collect::<Vec<Arc<Image>>>();
            let image_views = images.iter().map(|image| ImageView::new(image.clone(), device.clone()).unwrap()).collect();
            
            Ok(Arc::new(Self {
                swapchain_device,
                handle,
                format,
                images,
                image_views,
            }))
        }
    }
    
    pub fn format(&self) -> &vk::Format {
        &self.format
    }
    
    pub fn image(&self, index: usize) -> &Arc<Image> {
        self.images.get(index).unwrap()
    }
    
    pub fn image_view(&self, index: usize) -> &Arc<ImageView> {
        self.image_views.get(index).unwrap()
    }
}
