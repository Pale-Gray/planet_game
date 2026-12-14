use std::sync::Arc;

use ash::vk;

use crate::rendering::{Context, vulkan::{ImageDescriptorSet, ShaderModule}};

pub struct GraphicsPipeline {
    context: Arc<Context>,
    pipeline_layout: vk::PipelineLayout,
    handle: vk::Pipeline,
}

impl Drop for GraphicsPipeline {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping graphics pipeline");
        
        unsafe {
            self.context.device().destroy_pipeline(self.handle, None);
            self.context.device().destroy_pipeline_layout(self.pipeline_layout, None);
        }
    }
}

impl GraphicsPipeline {
    pub fn builder(context: Arc<Context>) -> GraphicsPipelineBuilder {
        GraphicsPipelineBuilder::new(context)
    }
    /// creates a graphics pipeline which contains
    /// a single push constant for a single device address in the vertex stage
    /// and has a triangle assembly
    /// with depth test and depth write enabled
    /// and scissor + viewport dynamic state
    /// and dynamic rendering enabled
    pub fn basic(context: Arc<Context>, shader_modules: &[Arc<ShaderModule>], descriptor_set_layouts: &[vk::DescriptorSetLayout], color_attachment_formats: &[vk::Format], depth_attachment_format: vk::Format) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let push_constant_ranges = [
                vk::PushConstantRange::default()
                    .stage_flags(vk::ShaderStageFlags::VERTEX)
                    .size(size_of::<vk::DeviceAddress>() as u32),
            ];
            
            let pipeline_layout_create_info = if descriptor_set_layouts.is_empty() {
                vk::PipelineLayoutCreateInfo::default()
                .push_constant_ranges(&push_constant_ranges)
            } else {
                vk::PipelineLayoutCreateInfo::default()
                .set_layouts(descriptor_set_layouts)
                .push_constant_ranges(&push_constant_ranges)
            };
            
            let pipeline_layout = context.device().create_pipeline_layout(&pipeline_layout_create_info, None)?;
            
            let vertex_input_state = vk::PipelineVertexInputStateCreateInfo::default();
            
            let input_assembly_state = vk::PipelineInputAssemblyStateCreateInfo::default()
                .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
            
            let shader_stages = shader_modules.iter().map(|shader_module| shader_module.make_shader_stage()).collect::<Vec<vk::PipelineShaderStageCreateInfo>>();
            
            let viewport_state = vk::PipelineViewportStateCreateInfo::default()
                .viewport_count(1)
                .scissor_count(1);
            
            let dynamic_states = [
                vk::DynamicState::SCISSOR,
                vk::DynamicState::VIEWPORT,
            ];
            
            let dynamic_state = vk::PipelineDynamicStateCreateInfo::default()
                .dynamic_states(&dynamic_states);
            
            let depth_stencil_state = vk::PipelineDepthStencilStateCreateInfo::default()
                .depth_test_enable(true)
                .depth_write_enable(true)
                .depth_compare_op(vk::CompareOp::LESS_OR_EQUAL);
            
            let mut rendering = vk::PipelineRenderingCreateInfo::default()
                .color_attachment_formats(color_attachment_formats)
                .depth_attachment_format(depth_attachment_format);
            
            let color_blend_attachment_states = [
                vk::PipelineColorBlendAttachmentState::default()
                    .color_write_mask(vk::ColorComponentFlags::RGBA)
            ];
            
            let color_blend_state = vk::PipelineColorBlendStateCreateInfo::default()
                .attachments(&color_blend_attachment_states);
            
            let rasterization_state = vk::PipelineRasterizationStateCreateInfo::default()
                .line_width(1.0)
                .cull_mode(vk::CullModeFlags::BACK)
                .front_face(vk::FrontFace::COUNTER_CLOCKWISE);
            
            let multisample_state = vk::PipelineMultisampleStateCreateInfo::default()
                .rasterization_samples(vk::SampleCountFlags::TYPE_1);
            
            let graphics_pipeline_create_infos = [
                vk::GraphicsPipelineCreateInfo::default()
                    .stages(&shader_stages)
                    .vertex_input_state(&vertex_input_state)
                    .input_assembly_state(&input_assembly_state)
                    .viewport_state(&viewport_state)
                    .rasterization_state(&rasterization_state)
                    .multisample_state(&multisample_state)
                    .depth_stencil_state(&depth_stencil_state)
                    .color_blend_state(&color_blend_state)
                    .dynamic_state(&dynamic_state)
                    .layout(pipeline_layout)
                    .push_next(&mut rendering)
            ];
            
            let handle = *context.device().create_graphics_pipelines(vk::PipelineCache::null(), &graphics_pipeline_create_infos, None).map_err(|(_, result)| result)?.first().unwrap();
            
            Ok(Arc::new(Self {
                context,
                pipeline_layout,
                handle,
            }))
        }
    }
    
    pub fn handle(&self) -> &vk::Pipeline {
        &self.handle
    }
    
    pub fn layout(&self) -> &vk::PipelineLayout {
        &self.pipeline_layout
    }
}

pub struct GraphicsPipelineBuilder {
    context: Arc<Context>,
    push_constant_ranges: Vec<vk::PushConstantRange>,
    descriptor_set_layouts: Vec<vk::DescriptorSetLayout>,
    shader_modules: Vec<Arc<ShaderModule>>,
    dynamic_states: Vec<vk::DynamicState>,
    viewport_count: Option<u32>,
    scissor_count: Option<u32>,
    depth_test_enable: Option<bool>,
    depth_write_enable: Option<bool>,
    depth_compare_op: Option<vk::CompareOp>,
    color_attachment_formats: Vec<vk::Format>,
    depth_attachment_format: Option<vk::Format>,
    line_width: Option<f32>,
    cull_mode: Option<vk::CullModeFlags>,
    front_face: Option<vk::FrontFace>,
}

impl GraphicsPipelineBuilder {
    fn new(context: Arc<Context>) -> Self {
        Self {
            context,
            push_constant_ranges: Vec::new(),
            descriptor_set_layouts: Vec::new(),
            shader_modules: Vec::new(),
            dynamic_states: Vec::new(),
            viewport_count: None,
            scissor_count: None,
            depth_test_enable: None,
            depth_write_enable: None,
            depth_compare_op: None,
            color_attachment_formats: Vec::new(),
            depth_attachment_format: None,
            line_width: None,
            cull_mode: None,
            front_face: None,
        }
    }
    
    pub fn with_push_constant_range(&mut self, shader_stages: vk::ShaderStageFlags, size: usize) -> &mut Self {
        self.push_constant_ranges.push(vk::PushConstantRange::default()
            .stage_flags(shader_stages)
            .size(size as u32));
        
        self
    }
    
    pub fn with_image_descriptor_set(&mut self, descriptor_set: &Arc<ImageDescriptorSet>) -> &mut Self {
        self.descriptor_set_layouts.push(*descriptor_set.layout());
        
        self
    }
    
    pub fn with_shader_module(&mut self, shader_module: Arc<ShaderModule>) -> &mut Self {
        self.shader_modules.push(shader_module);
        
        self
    }
    
    pub fn with_viewport_count(&mut self, viewport_count: u32) -> &mut Self {
        self.viewport_count = Some(viewport_count);
        
        self
    }
    
    pub fn with_scissor_count(&mut self, scissor_count: u32) -> &mut Self {
        self.scissor_count = Some(scissor_count);
        
        self
    }
    
    pub fn with_color_attachment_format(&mut self, format: vk::Format) -> &mut Self {
        self.color_attachment_formats.push(format);
        
        self
    }
    
    pub fn with_depth_attachment_format(&mut self, format: vk::Format) -> &mut Self {
        self.depth_attachment_format = Some(format);
        
        self
    }
    
    pub fn with_dynamic_state(&mut self, dynamic_state: vk::DynamicState) -> &mut Self {
        self.dynamic_states.push(dynamic_state);
        
        self
    }
    
    pub fn with_depth_state(&mut self, test_enable: bool, write_enable: bool, compare_op: vk::CompareOp) -> &mut Self {
        self.depth_test_enable = Some(test_enable);
        self.depth_write_enable = Some(write_enable);
        self.depth_compare_op = Some(compare_op);
        
        self
    }
    
    pub fn with_line_width(&mut self, line_width: f32) -> &mut Self {
        self.line_width = Some(line_width);
        
        self
    }
    
    pub fn with_cull_mode(&mut self, cull_mode: vk::CullModeFlags) -> &mut Self {
        self.cull_mode = Some(cull_mode);
        
        self
    }
    
    pub fn with_front_face(&mut self, front_face: vk::FrontFace) -> &mut Self {
        self.front_face = Some(front_face);
        
        self
    }
    
    pub fn build(&self) -> Result<Arc<GraphicsPipeline>, vk::Result> {
        unsafe {
            let mut pipeline_layout_create_info = vk::PipelineLayoutCreateInfo::default();
            if !self.push_constant_ranges.is_empty() {
                pipeline_layout_create_info = pipeline_layout_create_info.push_constant_ranges(&self.push_constant_ranges);
            }
            
            if !self.descriptor_set_layouts.is_empty() {
                pipeline_layout_create_info = pipeline_layout_create_info.set_layouts(&self.descriptor_set_layouts);
            }
            
            let pipeline_layout = self.context.device().create_pipeline_layout(&pipeline_layout_create_info, None)?;
            
            let vertex_input_state = vk::PipelineVertexInputStateCreateInfo::default();
            
            let input_assembly_state = vk::PipelineInputAssemblyStateCreateInfo::default()
                .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
            
            let shader_stages = self.shader_modules.iter().map(|shader_module| shader_module.make_shader_stage()).collect::<Vec<vk::PipelineShaderStageCreateInfo>>();
            
            let viewport_state = vk::PipelineViewportStateCreateInfo::default()
                .viewport_count(self.viewport_count.unwrap_or_default())
                .scissor_count(self.scissor_count.unwrap_or_default());
            
            let mut dynamic_state = vk::PipelineDynamicStateCreateInfo::default();
            if !self.dynamic_states.is_empty() {
                dynamic_state = dynamic_state.dynamic_states(&self.dynamic_states);
            }
            
            let depth_stencil_state = vk::PipelineDepthStencilStateCreateInfo::default()
                .depth_test_enable(self.depth_test_enable.unwrap_or_default())
                .depth_write_enable(self.depth_write_enable.unwrap_or_default())
                .depth_compare_op(self.depth_compare_op.unwrap_or_default());
            
            let mut rendering = vk::PipelineRenderingCreateInfo::default()
                .depth_attachment_format(self.depth_attachment_format.unwrap_or_default());
            
            if !self.color_attachment_formats.is_empty() {
                rendering = rendering.color_attachment_formats(&self.color_attachment_formats);
            }
            
            let color_blend_attachment_states = self.color_attachment_formats
                .iter()
                .map(|_| {
                    vk::PipelineColorBlendAttachmentState::default().color_write_mask(vk::ColorComponentFlags::RGBA)
                })
                .collect::<Vec<vk::PipelineColorBlendAttachmentState>>();
            
            let mut color_blend_state = vk::PipelineColorBlendStateCreateInfo::default();
            if !color_blend_attachment_states.is_empty() {
                color_blend_state = color_blend_state.attachments(&color_blend_attachment_states);
            }
            
            let rasterization_state = vk::PipelineRasterizationStateCreateInfo::default()
                .line_width(self.line_width.unwrap_or_default())
                .cull_mode(self.cull_mode.unwrap_or_default())
                .front_face(self.front_face.unwrap_or_default());
            
            let multisample_state = vk::PipelineMultisampleStateCreateInfo::default()
                .rasterization_samples(vk::SampleCountFlags::TYPE_1);
            
            let graphics_pipeline_create_infos = [
                vk::GraphicsPipelineCreateInfo::default()
                    .stages(&shader_stages)
                    .vertex_input_state(&vertex_input_state)
                    .input_assembly_state(&input_assembly_state)
                    .viewport_state(&viewport_state)
                    .rasterization_state(&rasterization_state)
                    .multisample_state(&multisample_state)
                    .depth_stencil_state(&depth_stencil_state)
                    .color_blend_state(&color_blend_state)
                    .dynamic_state(&dynamic_state)
                    .layout(pipeline_layout)
                    .push_next(&mut rendering)
            ];
            
            let handle = *self.context.device().create_graphics_pipelines(vk::PipelineCache::null(), &graphics_pipeline_create_infos, None).map_err(|(_, result)| result)?.first().unwrap();
            
            Ok(Arc::new(GraphicsPipeline {
                context: self.context.clone(),
                pipeline_layout,
                handle,
            }))
        }
    }
}
