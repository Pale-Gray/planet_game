use std::{ffi::c_char, sync::Arc};

use ash::vk;
use sdl3_sys::vulkan::SDL_Vulkan_GetInstanceExtensions;
use vk_mem::Alloc;
use winit::{
    raw_window_handle::{DisplayHandle, HasDisplayHandle},
    window::Window,
};

use crate::{
    rendering::vulkan::{Device, Instance, Queue},
    sdl,
};

const DESCRIPTOR_POOL_COUNT: u32 = 4096;

pub struct Context {
    window: sdl::Window,
    graphics_queue: Arc<Queue>,
    descriptor_pool: vk::DescriptorPool,
    command_pool: vk::CommandPool,
    compiler: shaderc::Compiler,
    allocator: vk_mem::Allocator,
    physical_device: vk::PhysicalDevice,
    device: Arc<Device>,
    instance: Arc<Instance>,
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
    pub fn from_window(window: &sdl::Window) -> Result<Arc<Self>, vk::Result> {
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

            let graphics_queue = Queue::new(device.handle(), graphics_queue_family_index);

            let mut allocator_create_info = vk_mem::AllocatorCreateInfo::new(
                instance.handle(),
                device.handle(),
                physical_device,
            );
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

            Ok(Arc::new(Self {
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

    pub fn instance(&self) -> &ash::Instance {
        self.instance.handle()
    }

    pub fn physical_device(&self) -> &vk::PhysicalDevice {
        &self.physical_device
    }

    pub fn device(&self) -> &ash::Device {
        self.device.handle()
    }

    pub fn graphics_queue(&self) -> &Arc<Queue> {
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
