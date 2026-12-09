use std::sync::Arc;

use ash::{khr, vk};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use crate::rendering::{Context, vulkan::{Image, ImageView}};

pub struct Swapchain {
    context: Arc<Context>,
    handle: vk::SwapchainKHR,
    swapchain_image_format: vk::Format,
    swapchain_images: Vec<Arc<Image>>,
    swapchain_image_views: Vec<Arc<ImageView>>,
    depth_image: Arc<Image>,
    depth_image_view: Arc<ImageView>,
    surface_handle: vk::SurfaceKHR,
}

impl Drop for Swapchain {
    fn drop(&mut self) {
        println!("dropping swapchain");
        
        unsafe {
            let swapchain_device = khr::swapchain::Device::new(self.context.instance(), self.context.device());
            let surface_instance = khr::surface::Instance::new(self.context.entry(), self.context.instance());
            
            swapchain_device.destroy_swapchain(self.handle, None);
            surface_instance.destroy_surface(self.surface_handle, None);
        }
    }
}

impl Swapchain {
    pub fn new(context: Arc<Context>) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let surface_instance = khr::surface::Instance::new(context.entry(), context.instance());
            
            let extent = vk::Extent2D::default()
                .width(context.window().inner_size().width)
                .height(context.window().inner_size().height);
            
            let surface_handle = ash_window::create_surface(
                context.entry(),
                context.instance(),
                context.window().display_handle().unwrap().as_raw(),
                context.window().window_handle().unwrap().as_raw(),
                None)?;
                
            let surface_capabilities = surface_instance.get_physical_device_surface_capabilities(*context.physical_device(), surface_handle)?;
            
            let swapchain_image_format = vk::Format::R8G8B8A8_SRGB;
            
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
            
            let swapchain_device = khr::swapchain::Device::new(context.instance(), context.device());
            
            let handle = swapchain_device.create_swapchain(&swapchain_create_info, None)?;
            
            let swapchain_images = swapchain_device
                .get_swapchain_images(handle)?
                .iter()
                .map(|&handle| Image::from_handle(handle, swapchain_image_format))
                .collect::<Vec<Arc<Image>>>();
            
            let depth_format = [
                vk::Format::D32_SFLOAT_S8_UINT,
                vk::Format::D16_UNORM_S8_UINT,
                vk::Format::D32_SFLOAT,
                vk::Format::D16_UNORM,
            ]
            .into_iter()
            .find(|&format| {
                let format_properties = context.instance().get_physical_device_format_properties(*context.physical_device(), format);
                
                format_properties.optimal_tiling_features.contains(vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT)
            })
            .unwrap();
            
            let swapchain_image_views = swapchain_images
                .iter()
                .map(|image| {
                    ImageView::new(context.clone(), image).unwrap()
                })
                .collect::<Vec<Arc<ImageView>>>();
            
            let depth_image = Image::new(context.clone(), depth_format, extent.width, extent.height)?;
            
            let depth_image_view = ImageView::new(context.clone(), &depth_image)?;
            
            Ok(Arc::new(Self {
                context,
                handle,
                swapchain_image_format,
                swapchain_images,
                swapchain_image_views,
                depth_image,
                depth_image_view,
                surface_handle,
            }))
        }
    }
    
    pub fn handle(&self) -> &vk::SwapchainKHR {
        &self.handle
    }
    
    pub fn image_count(&self) -> usize {
        self.swapchain_images.len()
    }
    
    pub fn image(&self, index: usize) -> Option<&Arc<Image>> {
        self.swapchain_images.get(index)
    }
    
    pub fn image_view(&self, index: usize) -> Option<&Arc<ImageView>> {
        self.swapchain_image_views.get(index)
    }
    
    pub fn image_format(&self) -> vk::Format {
        self.swapchain_image_format
    }
    
    pub fn depth_format(&self) -> vk::Format {
        self.depth_image.format()
    }
    
    pub fn depth_image(&self) -> &Arc<Image> {
        &self.depth_image
    }
    
    pub fn depth_image_view(&self) -> &Arc<ImageView> {
        &self.depth_image_view
    }
}
