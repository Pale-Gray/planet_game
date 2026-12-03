use std::ffi::CString;
use std::fs::File;
use std::io::Read;

use ash::Entry;
use ash::khr;
use ash::vk;
use ash::vk::SwapchainCreateInfoKHR;
use vk_mem::Alloc;
use winit::raw_window_handle::HasDisplayHandle;
use winit::raw_window_handle::HasWindowHandle;

pub struct GraphicsContext {
    entry: Entry,
    instance: ash::Instance,
    physical_device: vk::PhysicalDevice,
    device: ash::Device,
    graphics_queue: vk::Queue,
    graphics_queue_family_index: u32,
    allocator: vk_mem::Allocator,
    surface: vk::SurfaceKHR,
    swapchain: vk::SwapchainKHR,
    swapchain_image_format: vk::Format,
    swapchain_images: Vec<vk::Image>,
    swapchain_image_views: Vec<vk::ImageView>,
    depth_image: vk::Image,
    depth_image_format: vk::Format,
    depth_image_allocation: vk_mem::Allocation,
    depth_image_view: vk::ImageView,
    command_pool: vk::CommandPool,
    compiler: shaderc::Compiler,
}

impl GraphicsContext {
    pub fn allocator(&self) -> &vk_mem::Allocator {
        &self.allocator
    }

    pub fn graphics_queue(&self) -> &vk::Queue {
        &self.graphics_queue
    }

    pub fn device(&self) -> &ash::Device {
        &self.device
    }
    
    pub fn instance(&self) -> &ash::Instance {
        &self.instance
    }
    
    pub fn swapchain(&self) -> &vk::SwapchainKHR {
        &self.swapchain
    }
    
    pub fn depth_image(&self) -> &vk::Image {
        &self.depth_image
    }
    
    pub fn depth_image_allocation(&self) -> vk_mem::Allocation {
        self.depth_image_allocation
    }
    
    pub fn depth_image_view(&self) -> &vk::ImageView {
        &self.depth_image_view
    }
    
    pub fn swapchain_images(&self) -> &Vec<vk::Image> {
        &self.swapchain_images
    }
    
    pub fn swapchain_image_views(&self) -> &Vec<vk::ImageView> {
        &self.swapchain_image_views
    }

    pub fn create_from_window(window: &winit::window::Window) -> Self {
        unsafe {
            let entry = Entry::load().unwrap();
            
            let application_name = CString::new(window.title()).unwrap();
            
            let application_info = vk::ApplicationInfo::default()
                .api_version(vk::make_api_version(0, 1, 3, 0))
                .application_name(&application_name);
                
            let required_instance_extensions = ash_window::enumerate_required_extensions(window.display_handle().unwrap().as_raw()).unwrap();
                
            let instance_create_info = vk::InstanceCreateInfo::default()
                .application_info(&application_info)
                .enabled_extension_names(required_instance_extensions);
            
            let instance = entry.create_instance(&instance_create_info, None).unwrap();
        
            let physical_devices = instance.enumerate_physical_devices().unwrap();
            // TODO: better selection
            let physical_device = physical_devices
                .into_iter()
                .filter(|physical_device| {
                    instance
                        .get_physical_device_queue_family_properties(*physical_device)
                            .iter()
                            .filter(|properties| properties.queue_flags.contains(vk::QueueFlags::GRAPHICS))
                            .count() > 0
                })
                .next()
                .unwrap();
            
            let graphics_queue_create_info = vk::DeviceQueueCreateInfo::default()
                .queue_family_index(instance
                    .get_physical_device_queue_family_properties(physical_device)
                    .iter()
                    .enumerate()
                    .find_map(|(index, properties)| 
                        if properties.queue_flags.contains(vk::QueueFlags::GRAPHICS) {
                            Some(index as u32) 
                        } else { 
                            None 
                        })
                    .unwrap())
                .queue_priorities(&[1.0]);
                
            let graphics_queue_family_index = graphics_queue_create_info.queue_family_index;
                
            let queue_create_infos = [graphics_queue_create_info];
            let enabled_extension_names = [vk::KHR_SWAPCHAIN_NAME.as_ptr()];
            let enabled_device_features = vk::PhysicalDeviceFeatures::default()
                .sampler_anisotropy(true);
            let mut enabled_device_features_vk13 = vk::PhysicalDeviceVulkan13Features::default()
                .synchronization2(true)
                .dynamic_rendering(true);
            let mut enabled_device_features_vk12 = vk::PhysicalDeviceVulkan12Features::default()
                .descriptor_indexing(true)
                .shader_sampled_image_array_non_uniform_indexing(true)
                .descriptor_binding_variable_descriptor_count(true)
                .runtime_descriptor_array(true)
                .buffer_device_address(true);
            
            let device_create_info = vk::DeviceCreateInfo::default()
                .queue_create_infos(&queue_create_infos)
                .enabled_extension_names(&enabled_extension_names)
                .enabled_features(&enabled_device_features)
                .push_next(&mut enabled_device_features_vk12)
                .push_next(&mut enabled_device_features_vk13);
            
            let device = instance.create_device(physical_device, &device_create_info, None).unwrap();
            
            let graphics_queue = device.get_device_queue(graphics_queue_family_index, 0);
            
            let allocator_create_info = vk_mem::AllocatorCreateInfo::new(&instance, &device, physical_device);
            let allocator = vk_mem::Allocator::new(allocator_create_info).unwrap();
            
            let surface = ash_window::create_surface(&entry, &instance, window.display_handle().unwrap().as_raw(), window.window_handle().unwrap().as_raw(), None).unwrap();
            
            let surface_capabilities_instance = khr::surface::Instance::new(&entry, &instance);
            let surface_capabilities = surface_capabilities_instance.get_physical_device_surface_capabilities(physical_device, surface).unwrap();
            
            let surface_extent = vk::Extent2D::default()
                    .width(window.inner_size().width)
                    .height(window.inner_size().height);
            
            let swapchain_create_info = vk::SwapchainCreateInfoKHR::default()
                .surface(surface)
                .min_image_count(surface_capabilities.min_image_count)
                .image_format(vk::Format::R8G8B8A8_SRGB)
                .image_color_space(vk::ColorSpaceKHR::SRGB_NONLINEAR)
                .image_extent(surface_extent)
                .image_array_layers(1)
                .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
                .pre_transform(vk::SurfaceTransformFlagsKHR::IDENTITY)
                .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
                .present_mode(vk::PresentModeKHR::FIFO);
            
            let swapchain_device = khr::swapchain::Device::new(&instance, &device);
            let swapchain = swapchain_device.create_swapchain(&swapchain_create_info, None).unwrap();
            
            let swapchain_images = swapchain_device.get_swapchain_images(swapchain).unwrap();
            let mut swapchain_image_views = Vec::new();
            
            for swapchain_image in &swapchain_images {
                let image_view_create_info = vk::ImageViewCreateInfo::default()
                    .image(*swapchain_image)
                    .view_type(vk::ImageViewType::TYPE_2D)
                    .format(vk::Format::R8G8B8A8_SRGB)
                    .subresource_range(vk::ImageSubresourceRange::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .level_count(1)
                        .layer_count(1)
                    );
                
                swapchain_image_views.push(device.create_image_view(&image_view_create_info, None).unwrap());
            }
            
            let depth_image_format = [vk::Format::D32_SFLOAT, vk::Format::D16_UNORM]
                .into_iter()
                .find(|&format| {
                    instance.get_physical_device_format_properties(physical_device, format).optimal_tiling_features.contains(vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT)
                })
                .unwrap();
            
            let depth_image_create_info = vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(depth_image_format)
                .extent(vk::Extent3D::default()
                    .width(window.inner_size().width)
                    .height(window.inner_size().height)
                    .depth(1))
                .mip_levels(1)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT)
                .initial_layout(vk::ImageLayout::UNDEFINED);
            
            let depth_image_allocation_create_info = vk_mem::AllocationCreateInfo {
                flags: vk_mem::AllocationCreateFlags::DEDICATED_MEMORY,
                usage: vk_mem::MemoryUsage::Auto,
                ..Default::default()
            };
            
            let depth_image = allocator.create_image(&depth_image_create_info, &depth_image_allocation_create_info).unwrap();
            
            let depth_image_view_create_info = vk::ImageViewCreateInfo::default()
                .image(depth_image.0)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(depth_image_format)
                .subresource_range(vk::ImageSubresourceRange::default()
                    .aspect_mask(vk::ImageAspectFlags::DEPTH)
                    .level_count(1)
                    .layer_count(1)
                );
            
            let depth_image_view = device.create_image_view(&depth_image_view_create_info, None).unwrap();
            
            let command_pool_create_info = vk::CommandPoolCreateInfo::default()
                .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER)
                .queue_family_index(graphics_queue_family_index);
            
            let command_pool = device.create_command_pool(&command_pool_create_info, None).unwrap();
            
            let compiler = shaderc::Compiler::new().unwrap();
            
            Self {
                entry,
                instance,
                physical_device,
                device,
                graphics_queue,
                graphics_queue_family_index,
                allocator,
                surface,
                swapchain,
                swapchain_image_format: vk::Format::R8G8B8A8_SRGB,
                swapchain_images,
                swapchain_image_views,
                depth_image: depth_image.0,
                depth_image_format,
                depth_image_allocation: depth_image.1,
                depth_image_view,
                command_pool,
                compiler,
            }
        }
    }
    
    pub fn create_basic_graphics_pipeline(&self, vertex_shader_module: vk::ShaderModule, fragment_shader_module: vk::ShaderModule) -> (vk::Pipeline, vk::PipelineLayout) {
        unsafe {
            let push_constant_ranges = [
                vk::PushConstantRange::default()
                    .size(size_of::<vk::DeviceSize>() as u32)
                    .stage_flags(vk::ShaderStageFlags::VERTEX)
            ];
        
            let pipeline_layout_create_info = vk::PipelineLayoutCreateInfo::default()
                .push_constant_ranges(&push_constant_ranges);
            
            let pipeline_layout = self.device.create_pipeline_layout(&pipeline_layout_create_info, None).unwrap();
            
            let vertex_input_state = vk::PipelineVertexInputStateCreateInfo::default();
            
            let input_assembly_state = vk::PipelineInputAssemblyStateCreateInfo::default()
                .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
            
            let shader_stages = [
                vk::PipelineShaderStageCreateInfo::default()
                    .stage(vk::ShaderStageFlags::VERTEX)
                    .module(vertex_shader_module)
                    .name(c"main"),
                vk::PipelineShaderStageCreateInfo::default()
                    .stage(vk::ShaderStageFlags::FRAGMENT)
                    .module(fragment_shader_module)
                    .name(c"main"),
            ];
            
            let viewport_state_create_info = vk::PipelineViewportStateCreateInfo {
                viewport_count: 1,
                scissor_count: 1,
                ..Default::default()
            };
            
            let dynamic_states = [
                vk::DynamicState::SCISSOR,
                vk::DynamicState::VIEWPORT,
            ];
            
            let dynamic_state_create_info = vk::PipelineDynamicStateCreateInfo::default()
                .dynamic_states(&dynamic_states);
            
            let depth_stencil_state_create_info = vk::PipelineDepthStencilStateCreateInfo::default()
                .depth_test_enable(true)
                .depth_write_enable(true)
                .depth_compare_op(vk::CompareOp::LESS_OR_EQUAL);
            
            let color_attachment_formats = [
                self.swapchain_image_format,
            ];
            
            let mut rendering_create_info = vk::PipelineRenderingCreateInfo::default()
                .color_attachment_formats(&color_attachment_formats)
                .depth_attachment_format(self.depth_image_format);
            
            let blend_attachment_states = [
                vk::PipelineColorBlendAttachmentState::default()
                    .color_write_mask(vk::ColorComponentFlags::RGBA)
            ];
            
            let color_blend_state_create_info = vk::PipelineColorBlendStateCreateInfo::default()
                .attachments(&blend_attachment_states);
            
            let rasterization_state_create_info = vk::PipelineRasterizationStateCreateInfo::default()
                .line_width(1.0);
            
            let multisample_state_create_info = vk::PipelineMultisampleStateCreateInfo::default()
                .rasterization_samples(vk::SampleCountFlags::TYPE_1);
            
            let graphics_pipeline_create_infos = [
                vk::GraphicsPipelineCreateInfo::default()
                    .stages(&shader_stages)
                    .vertex_input_state(&vertex_input_state)
                    .input_assembly_state(&input_assembly_state)
                    .viewport_state(&viewport_state_create_info)
                    .rasterization_state(&rasterization_state_create_info)
                    .multisample_state(&multisample_state_create_info)
                    .depth_stencil_state(&depth_stencil_state_create_info)
                    .color_blend_state(&color_blend_state_create_info)
                    .dynamic_state(&dynamic_state_create_info)
                    .layout(pipeline_layout)
                    .push_next(&mut rendering_create_info),
            ];
            
            (*self.device.create_graphics_pipelines(vk::PipelineCache::null(), &graphics_pipeline_create_infos, None).unwrap().first().unwrap(), pipeline_layout)
        }
    }
    
    pub fn destroy(&mut self) {
        unsafe {
            self.allocator.destroy_image(self.depth_image, &mut self.depth_image_allocation);
            
            self.device.destroy_command_pool(self.command_pool, None);
            
            for image_view in self.swapchain_image_views.iter().chain([&self.depth_image_view]) {
                self.device.destroy_image_view(*image_view, None);
            }
            
            let swapchain_device = khr::swapchain::Device::new(&self.instance, &self.device);
            swapchain_device.destroy_swapchain(self.swapchain, None);
            
            self.device.destroy_device(None);
            
            let surface_instance = khr::surface::Instance::new(&self.entry, &self.instance);
            surface_instance.destroy_surface(self.surface, None);
            
            self.instance.destroy_instance(None);
        }
    }
    
    pub fn create_fence(&self, signaled: bool) -> vk::Fence {
        unsafe {
            let mut fence_create_info = vk::FenceCreateInfo::default();
            if signaled {
                fence_create_info.flags = vk::FenceCreateFlags::SIGNALED;
            }
                    
            self.device.create_fence(&fence_create_info, None).unwrap()
        }
    }
    
    pub fn create_semaphore(&self) -> vk::Semaphore {
        unsafe {
            let semaphore_create_info = vk::SemaphoreCreateInfo::default();
            self.device.create_semaphore(&semaphore_create_info, None).unwrap()
        }
    }
    
    pub fn create_command_buffer(&self) -> vk::CommandBuffer {
        unsafe {
            let command_buffer_allocate_info = vk::CommandBufferAllocateInfo::default()
                .command_pool(self.command_pool)
                .command_buffer_count(1);
                    
            *self.device.allocate_command_buffers(&command_buffer_allocate_info).unwrap().first().unwrap()
        }
    }
    
    pub fn create_shader_module_from_file(&self, shader_kind: shaderc::ShaderKind, path: &str) -> vk::ShaderModule {
        unsafe {
            let mut file = File::open(path).unwrap();
            let mut file_contents = String::new();
            file.read_to_string(&mut file_contents);
            
            let artifact = self.compiler.compile_into_spirv(&file_contents, shader_kind, "", "main", None).unwrap();
            
            let shader_module_create_info = vk::ShaderModuleCreateInfo::default()
                .code(artifact.as_binary());
            
            self.device.create_shader_module(&shader_module_create_info, None).unwrap()
        }
    }
    
    pub fn create_general_image_memory_barrier(&self, image: vk::Image, aspect_mask: vk::ImageAspectFlags, old_layout: vk::ImageLayout, new_layout: vk::ImageLayout) -> vk::ImageMemoryBarrier2 {
        vk::ImageMemoryBarrier2::default()
            .src_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
            .src_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
            .dst_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
            .dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
            .image(image)
            .subresource_range(vk::ImageSubresourceRange::default()
                .aspect_mask(aspect_mask)
                .level_count(1)
                .layer_count(1)
            )
            .old_layout(old_layout)
            .new_layout(new_layout)
    }
}
