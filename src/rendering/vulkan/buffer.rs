use std::{ffi::c_void, marker::PhantomData, sync::Arc};

use ash::vk;
use vk_mem::Alloc;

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

use crate::rendering::{
    Context,
    vulkan::{CommandBuffer, Fence},
};

pub struct Buffer<T> {
    phantom: PhantomData<T>,
    context: Arc<Context>,
    allocation: vk_mem::Allocation,
    handle: vk::Buffer,
    buffer_size: usize,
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
    pub fn sized(context: Arc<Context>, element_count: usize) -> Result<Arc<Self>, vk::Result> {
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

            Ok(Arc::new(Self {
                phantom: PhantomData,
                context,
                handle,
                allocation,
                buffer_size,
                device_address,
            }))
        }
    }

    pub fn from_slice(context: Arc<Context>, slice: &[T]) -> Result<Arc<Self>, vk::Result> {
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

            let buffer = Arc::new(Self {
                phantom: PhantomData,
                context,
                allocation,
                handle,
                buffer_size,
                device_address,
            });

            buffer.update(0, slice);
            Ok(buffer)
        }
    }

    pub fn mapped_from_slice(context: Arc<Context>, slice: &[T]) -> Result<Arc<Self>, vk::Result> {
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

            Ok(Arc::new(Self {
                phantom: PhantomData,
                context,
                handle,
                allocation,
                buffer_size,
                device_address,
            }))
        }
    }

    pub fn update(&self, element_offset: usize, data: &[T]) {
        let data_size = size_of_val(data);
        let data_offset = size_of::<T>() * element_offset;

        if data_offset + data_size > self.buffer_size {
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
                *command_buffer.handle(),
                temp_buffer.handle,
                self.handle,
                &buffer_copy_regions,
            );
        }

        command_buffer.end().unwrap();

        let command_buffers = [*command_buffer.handle()];

        let submits = [vk::SubmitInfo::default().command_buffers(&command_buffers)];

        unsafe {
            self.context
                .device()
                .queue_submit(
                    *self.context.graphics_queue().handle(),
                    &submits,
                    *fence.handle(),
                )
                .unwrap();
            self.context
                .device()
                .wait_for_fences(&[*fence.handle()], true, u64::MAX)
                .unwrap();
        }
    }

    pub fn device_address(&self) -> vk::DeviceAddress {
        self.device_address
    }
}
