use std::{ffi::CString, sync::Arc};

use ash::vk;
use winit::{raw_window_handle::{HasDisplayHandle, HasWindowHandle}, window::Window};

use crate::rendering::vulkan::{Image, Queue, Swapchain};

pub struct Context {
    window: Arc<Window>,
    entry: Arc<ash::Entry>,
    instance: Arc<ash::Instance>,
    physical_device: Arc<vk::PhysicalDevice>,
    device: Arc<ash::Device>,
    graphics_queue: Arc<Queue>,
    allocator: Arc<vk_mem::Allocator>,
    surface: Arc<vk::SurfaceKHR>,
    swapchain: Arc<Swapchain>,
    depth_image: Arc<Image>,
}

impl Drop for Context {
    fn drop(&mut self) {
        unsafe {
            self.device.destroy_device(None);
            self.instance.destroy_instance(None);
        }
    }
}

impl Context {
    pub fn from_window(window: Arc<Window>) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let entry = Arc::new(ash::Entry::load().unwrap());
            
            let application_name = CString::new(window.title()).unwrap();
            
            let application_info = vk::ApplicationInfo::default()
                .application_name(&application_name)
                .api_version(vk::API_VERSION_1_3);
            
            let instance_extensions = ash_window::enumerate_required_extensions(window.display_handle().unwrap().as_raw()).unwrap();
            
            let instance_create_info = vk::InstanceCreateInfo::default()
                .application_info(&application_info)
                .enabled_extension_names(instance_extensions);
            
            let instance = Arc::new(entry.create_instance(&instance_create_info, None)?);
            
            let (graphics_queue_family_index, physical_device) = instance
                .enumerate_physical_devices()
                .unwrap()
                .into_iter()
                .find_map(|physical_device| {
                    instance
                        .get_physical_device_queue_family_properties(physical_device)
                        .iter()
                        .enumerate()
                        .find(|(_, properties)| properties.queue_flags.contains(vk::QueueFlags::GRAPHICS))
                        .map(|(index, _)| (index as u32, Arc::new(physical_device)))
                })
                .unwrap();
        
            let queue_priorities = [1.0];
            let queue_create_infos = [
                vk::DeviceQueueCreateInfo::default()
                    .queue_family_index(graphics_queue_family_index)
                    .queue_priorities(&queue_priorities),
            ];
            
            let device_extensions = [vk::KHR_SWAPCHAIN_NAME.as_ptr()];
            
            let mut physical_device_features_vk12 = vk::PhysicalDeviceVulkan12Features::default()
                .descriptor_indexing(true)
                .shader_sampled_image_array_non_uniform_indexing(true)
                .descriptor_binding_variable_descriptor_count(true)
                .runtime_descriptor_array(true)
                .buffer_device_address(true);
            
            let mut physical_device_features_vk13 = vk::PhysicalDeviceVulkan13Features::default()
                .synchronization2(true)
                .dynamic_rendering(true);
            
            let physical_device_features = vk::PhysicalDeviceFeatures::default()
                .sampler_anisotropy(true);
            
            let device_create_info = vk::DeviceCreateInfo::default()
                .queue_create_infos(&queue_create_infos)
                .enabled_extension_names(&device_extensions)
                .enabled_features(&physical_device_features)
                .push_next(&mut physical_device_features_vk12)
                .push_next(&mut physical_device_features_vk13);
            
            let device = Arc::new(instance.create_device(*physical_device, &device_create_info, None)?);
            
            let graphics_queue = Queue::new(device.get_device_queue(graphics_queue_family_index, 0), graphics_queue_family_index);
            
            let allocator_create_info = vk_mem::AllocatorCreateInfo::new(&instance, &device, *physical_device);
            
            let allocator = Arc::new(vk_mem::Allocator::new(allocator_create_info)?);
            
            let surface = Arc::new(ash_window::create_surface(&entry, &instance, window.display_handle().unwrap().as_raw(), window.window_handle().unwrap().as_raw(), None)?);
            
            let swapchain = Swapchain::new(window.clone(), entry.clone(), instance.clone(), device.clone(), allocator.clone(), physical_device.clone(), surface.clone())?;
            
            let depth_format = [
                vk::Format::D32_SFLOAT_S8_UINT,
                vk::Format::D16_UNORM_S8_UINT,
                vk::Format::D32_SFLOAT,
                vk::Format::D16_UNORM
            ]
            .into_iter()
            .find(|&format| {
                instance.get_physical_device_format_properties(*physical_device, format).optimal_tiling_features.contains(vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT)
            })
            .unwrap();
            
            let depth_image = Image::new(
                device.clone(),
                allocator.clone(),
                window.inner_size().width,
                window.inner_size().height,
                1,
                depth_format
            )?;
            
            Ok(
                Arc::new(Self {
                    window,
                    entry,
                    instance,
                    physical_device,
                    device,
                    graphics_queue,
                    allocator,
                    surface,
                    swapchain,
                    depth_image,
                })
            )
        }
    }
}
