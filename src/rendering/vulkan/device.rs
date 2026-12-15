use std::sync::Arc;

use ash::vk;

use crate::rendering::vulkan::Instance;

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
        instance: &Arc<Instance>,
        physical_device: &vk::PhysicalDevice,
        device_create_info: &vk::DeviceCreateInfo,
    ) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let handle =
                instance
                    .handle()
                    .create_device(*physical_device, device_create_info, None)?;

            Ok(Arc::new(Self { handle }))
        }
    }

    pub fn handle(&self) -> &ash::Device {
        &self.handle
    }
}
