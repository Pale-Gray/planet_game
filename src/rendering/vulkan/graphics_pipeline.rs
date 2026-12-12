use std::sync::Arc;

use ash::vk;

use crate::rendering::{Context, vulkan::ShaderModule};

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
            
            let pipeline_layout_create_info = vk::PipelineLayoutCreateInfo::default()
                .set_layouts(&descriptor_set_layouts)
                .push_constant_ranges(&push_constant_ranges);
            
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
                .line_width(1.0);
            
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
