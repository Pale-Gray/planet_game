use std::{fs::File, io::Read, num::NonZero, sync::Arc};
use shaderc::{Compiler, ShaderKind};
use vulkano::{DeviceSize, Version, VulkanLibrary, buffer::{Buffer, BufferCreateInfo, BufferUsage}, command_buffer::{CommandBufferBeginInfo, CommandBufferLevel, CommandBufferUsage, RecordingCommandBuffer, allocator::{StandardCommandBufferAllocator, StandardCommandBufferAllocatorCreateInfo}}, device::{Device, DeviceCreateInfo, DeviceExtensions, DeviceFeatures, Queue, QueueCreateInfo, QueueFlags, physical::PhysicalDevice}, format::{Format, FormatFeatures}, image::{Image, ImageAspects, ImageCreateInfo, ImageLayout, ImageSubresourceRange, ImageTiling, ImageType, ImageUsage, SampleCount, view::ImageView}, instance::{Instance, InstanceCreateInfo}, memory::{DeviceAlignment, allocator::{AllocationCreateInfo, DeviceLayout, MemoryTypeFilter, StandardMemoryAllocator}}, pipeline::{DynamicState, GraphicsPipeline, PipelineLayout, PipelineShaderStageCreateInfo, graphics::{GraphicsPipelineCreateInfo, color_blend::{ColorBlendAttachmentState, ColorBlendState}, depth_stencil::{CompareOp, DepthState, DepthStencilState}, input_assembly::InputAssemblyState, multisample::MultisampleState, rasterization::RasterizationState, subpass::{PipelineRenderingCreateInfo, PipelineSubpassType}, vertex_input::VertexInputState, viewport::{Scissor, Viewport, ViewportState}}, layout::{PipelineLayoutCreateInfo, PushConstantRange}}, shader::{ShaderModule, ShaderModuleCreateInfo, ShaderStages}, swapchain::{Surface, Swapchain, SwapchainCreateInfo}, sync::{AccessFlags, ImageMemoryBarrier, PipelineStages, fence::{Fence, FenceCreateFlags, FenceCreateInfo}, semaphore::{Semaphore, SemaphoreCreateInfo}}};
use winit::window::Window;

#[allow(unused)]
pub struct GraphicsContext {
    vulkan: Arc<VulkanLibrary>,
    instance: Arc<Instance>,
    surface: Arc<Surface>,
    physical_device: Arc<PhysicalDevice>,
    device: Arc<Device>,
    graphics_queue: Arc<Queue>,
    memory_allocator: Arc<StandardMemoryAllocator>,
    command_buffer_allocator: Arc<StandardCommandBufferAllocator>,
    swapchain: Arc<Swapchain>,
    swapchain_images: Vec<Arc<Image>>,
    swapchain_image_views: Vec<Arc<ImageView>>,
    depth_image: Arc<Image>,
    depth_image_view: Arc<ImageView>,
    spirv_compiler: Compiler,
}

#[allow(unused)]
impl GraphicsContext {
    /// note: clones already
    pub fn device(&self) -> Arc<Device> {
        self.device.clone()
    }

    /// note: clones already
    pub fn graphics_queue(&self) -> Arc<Queue> {
        self.graphics_queue.clone()
    }

    /// note: clones already
    pub fn swapchain(&self) -> Arc<Swapchain> {
        self.swapchain.clone()
    }
    
    /// note: clones already
    pub fn swapchain_image(&self, image_index: u32) -> Arc<Image> {
        self.swapchain_images.get(image_index as usize).unwrap().clone()
    }
    
    /// note: clones already
    pub fn swapchain_image_view(&self, image_index: u32) -> Arc<ImageView> {
        self.swapchain_image_views.get(image_index as usize).unwrap().clone()
    }
    
    /// note: clones already
    pub fn depth_image(&self) -> Arc<Image> {
        self.depth_image.clone()
    }
    
    /// note: clones already
    pub fn depth_image_view(&self) -> Arc<ImageView> {
        self.depth_image_view.clone()
    }

    /// note: this is very hardcoded and gives you a default depth buffer in either D32_SFLOAT or D16_UNORM format, and hopefully an srgb swapchain, as well as just selecting the first available suitable device
    pub fn new(window: Arc<Window>) -> Self {
        let vulkan = VulkanLibrary::new().unwrap();
        let instance = Instance::new(vulkan.clone(), InstanceCreateInfo {
            enabled_extensions: Surface::required_extensions(&window.clone()).unwrap(),
            ..InstanceCreateInfo::application_from_cargo_toml()
        }).unwrap();
        
        let surface = Surface::from_window(instance.clone(), window.clone()).unwrap();
        let requested_device_extensions = DeviceExtensions {
            khr_swapchain: true,
            ..Default::default()
        };
        
        let physical_device = instance.enumerate_physical_devices().unwrap().find(|device| device.supported_extensions().contains(&requested_device_extensions)).expect("Could not find suitable physical device");

        println!("Physical device:\n\tname: {}\n\tdriver: {}\n\tdrvier version: {}", 
            physical_device.properties().device_name,
            physical_device.properties().driver_name.clone().unwrap_or("Unknown".into()),
            Version::from(physical_device.properties().driver_version)
        );

        let graphics_queue_create_info = physical_device.queue_family_properties()
            .iter()
            .enumerate()
            .find(|(index, properties)| properties.queue_flags.contains(QueueFlags::GRAPHICS) && physical_device.surface_support(*index as u32, &surface).unwrap())
            .map(|(index, _)| QueueCreateInfo {
                queue_family_index: index as u32,
                queues: vec![1.0],
                ..Default::default()
            })
            .expect("Could not find a suitable graphics queue family");
        
        let device_create_info = DeviceCreateInfo {
            enabled_features: DeviceFeatures {
                sampler_anisotropy: true,
                descriptor_indexing: true,
                shader_sampled_image_array_non_uniform_indexing: true,
                descriptor_binding_variable_descriptor_count: true,
                runtime_descriptor_array: true,
                buffer_device_address: true,
                synchronization2: true,
                dynamic_rendering: true,
                ..Default::default()
            },
            enabled_extensions: requested_device_extensions,
            queue_create_infos: vec![graphics_queue_create_info],
            ..DeviceCreateInfo::default()
        };
        
        let (device, mut queue_iter) = Device::new(physical_device.clone(), device_create_info).unwrap();
        let graphics_queue = queue_iter.next().unwrap();
        
        let memory_allocator = Arc::new(StandardMemoryAllocator::new_default(device.clone()));
        
        let command_buffer_allocator_create_info = StandardCommandBufferAllocatorCreateInfo {
            ..Default::default()
        };
        let command_buffer_allocator = Arc::new(StandardCommandBufferAllocator::new(device.clone(), command_buffer_allocator_create_info));
        
        let surface_capabilities = physical_device.surface_capabilities(&surface, Default::default()).unwrap();
        
        let swapchain_create_info = SwapchainCreateInfo {
            min_image_count: surface_capabilities.min_image_count,
            image_format: physical_device.surface_formats(&surface, Default::default()).unwrap()[0].0,
            image_extent: window.inner_size().into(),
            image_usage: ImageUsage::COLOR_ATTACHMENT,
            composite_alpha: surface_capabilities.supported_composite_alpha.into_iter().next().unwrap(),
            ..Default::default()
        };
        let swapchain = Swapchain::new(device.clone(), surface.clone(), swapchain_create_info).unwrap();
        
        let mut swapchain_images = Vec::new();
        for swapchain_image in &swapchain.1 {
            swapchain_images.push(swapchain_image.clone());
        }
        
        let mut swapchain_image_views = Vec::new();
        for swapchain_image in &swapchain.1 {
            swapchain_image_views.push(ImageView::new_default(swapchain_image.clone()).unwrap());
        }
        
        let swapchain = swapchain.0;
        
        let depth_image_create_info = ImageCreateInfo {
            image_type: ImageType::Dim2d,
            format: [Format::D32_SFLOAT, Format::D16_UNORM]
                .iter()
                .find_map(|&format| {
                    if physical_device.format_properties(format).unwrap().optimal_tiling_features.contains(FormatFeatures::DEPTH_STENCIL_ATTACHMENT) {
                        Some(format)
                    } else {
                        None
                    }
                })
                .unwrap(),
            extent: [window.inner_size().width, window.inner_size().height, 1],
            mip_levels: 1,
            array_layers: 1,
            samples: SampleCount::Sample1,
            tiling: ImageTiling::Optimal,
            usage: ImageUsage::DEPTH_STENCIL_ATTACHMENT,
            initial_layout: ImageLayout::Undefined,
            ..Default::default()
        };
        
        let depth_image = Image::new(memory_allocator.clone(), depth_image_create_info, AllocationCreateInfo {
            memory_type_filter: MemoryTypeFilter::PREFER_HOST,
            ..Default::default()
        }).unwrap();
        
        let depth_image_view = ImageView::new_default(depth_image.clone()).unwrap();
        
        let spirv_compiler = Compiler::new().unwrap();
        
        Self {
            vulkan,
            instance,
            surface,
            physical_device,
            device,
            graphics_queue,
            memory_allocator,
            command_buffer_allocator,
            swapchain,
            swapchain_images,
            swapchain_image_views,
            depth_image,
            depth_image_view,
            spirv_compiler,
        }
    }
    
    /// note: this is a very hardcoded graphics pipeline that expects you to pass a single buffer address for grabbing vertices, with a single attachment to the swapchain, and a depth attachment
    pub fn create_graphics_pipeline(&self, vertex_shader_module: Arc<ShaderModule>, fragment_shader_module: Arc<ShaderModule>) -> Arc<GraphicsPipeline> {
        let layout = PipelineLayout::new(
            self.device.clone(),
            PipelineLayoutCreateInfo {
                push_constant_ranges: vec![PushConstantRange { stages: ShaderStages::VERTEX, size: DeviceSize::BITS, offset: 0 }],
                ..Default::default()
            }
        )
        .unwrap();
        
        GraphicsPipeline::new(
            self.device.clone(),
            None,
            GraphicsPipelineCreateInfo {
                stages: [
                    PipelineShaderStageCreateInfo::new(vertex_shader_module.entry_point("main").unwrap()),
                    PipelineShaderStageCreateInfo::new(fragment_shader_module.entry_point("main").unwrap()),
                ].into_iter().collect(),
                depth_stencil_state: Some(DepthStencilState {
                    depth: Some(DepthState {
                        write_enable: true,
                        compare_op: CompareOp::LessOrEqual,
                    }),
                    stencil: None,
                    ..Default::default()
                }),
                vertex_input_state: Some(VertexInputState::default()),
                input_assembly_state: Some(InputAssemblyState::default()),
                viewport_state: Some(ViewportState {
                    viewports: [Viewport::default()].into_iter().collect(),
                    scissors: [Scissor::default()].into_iter().collect(),
                    ..Default::default()
                }),
                rasterization_state: Some(RasterizationState::default()),
                multisample_state: Some(MultisampleState::default()),
                color_blend_state: Some(ColorBlendState {
                    attachments: vec![ColorBlendAttachmentState::default()],
                    ..Default::default()
                }),
                dynamic_state: [DynamicState::Scissor, DynamicState::Viewport].into_iter().collect(),
                subpass: Some(PipelineSubpassType::BeginRendering(PipelineRenderingCreateInfo {
                    color_attachment_formats: vec![Some(self.swapchain.clone().image_format())],
                    depth_attachment_format: Some(self.depth_image.clone().format()),
                    ..Default::default()
                })),
                ..GraphicsPipelineCreateInfo::layout(layout)
            },
        )
        .unwrap()
    }
    
    pub fn create_shader_module(&self, shader_kind: ShaderKind, path: &str) -> Arc<ShaderModule> {
        let mut file = File::open(path).unwrap();
        let mut text = String::new();
        file.read_to_string(&mut text).unwrap();
        
        let compiled_spirv = self.spirv_compiler.compile_into_spirv(&text, shader_kind, path, "main", None).unwrap();
        
        unsafe { 
            ShaderModule::new(self.device.clone(), ShaderModuleCreateInfo::new(compiled_spirv.as_binary())).unwrap() 
        }
    }
    
    pub fn create_semaphore(&self) -> Arc<Semaphore> {
        Arc::new(Semaphore::new(self.device.clone(), SemaphoreCreateInfo::default()).unwrap())
    }
    
    pub fn create_fence(&self, signaled: bool) -> Arc<Fence> {
        if signaled {
            Arc::new(Fence::new(self.device.clone(), FenceCreateInfo { flags: FenceCreateFlags::SIGNALED, ..Default::default() }).unwrap())
        } else {
            Arc::new(Fence::new(self.device.clone(), FenceCreateInfo::default()).unwrap())
        }
    }
    
    /// note: this creates a buffer aligned to one byte
    pub fn create_buffer<T>(&self, len: u64) -> Arc<Buffer> {
        Buffer::new(self.memory_allocator.clone(), BufferCreateInfo {
            usage:
                BufferUsage::TRANSFER_SRC |
                BufferUsage::TRANSFER_DST |
                BufferUsage::UNIFORM_TEXEL_BUFFER |
                BufferUsage::STORAGE_TEXEL_BUFFER |
                BufferUsage::UNIFORM_BUFFER |
                BufferUsage::STORAGE_BUFFER |
                BufferUsage::INDEX_BUFFER |
                BufferUsage::VERTEX_BUFFER |
                BufferUsage::INDIRECT_BUFFER |
                BufferUsage::SHADER_DEVICE_ADDRESS,
            ..Default::default()
        },
        AllocationCreateInfo {
            memory_type_filter:
                MemoryTypeFilter::PREFER_DEVICE |
                MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
            ..Default::default()
        },
        DeviceLayout::new(NonZero::<u64>::new(size_of::<T>() as u64 * len).unwrap(), DeviceAlignment::new(1).unwrap()).unwrap())
        .unwrap()
    }
    
    /// note: this just uses the graphics queue and is one time submit
    pub fn create_recording_command_buffer(&mut self) -> RecordingCommandBuffer {
        RecordingCommandBuffer::new(self.command_buffer_allocator.clone(), self.graphics_queue.clone().queue_family_index(), CommandBufferLevel::Primary, CommandBufferBeginInfo { usage: CommandBufferUsage::OneTimeSubmit, ..Default::default() }).unwrap()
    }
    
    // note: please clone the image uwu
    pub fn general_image_memory_barrier(&self, image: Arc<Image>, old_layout: ImageLayout, new_layout: ImageLayout, aspects: ImageAspects) -> ImageMemoryBarrier {
        ImageMemoryBarrier {
            src_stages: PipelineStages::ALL_COMMANDS,
            src_access: AccessFlags::MEMORY_READ | AccessFlags::MEMORY_WRITE,
            dst_stages: PipelineStages::ALL_COMMANDS,
            dst_access: AccessFlags::MEMORY_READ | AccessFlags::MEMORY_WRITE,
            old_layout,
            new_layout,
            subresource_range: ImageSubresourceRange {
                aspects,
                mip_levels: 0..1,
                array_layers: 0..1,
            },
            ..ImageMemoryBarrier::image(image)
        }
    }
}
