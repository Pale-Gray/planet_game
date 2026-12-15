use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    sync::Arc,
};

use ash::vk;

use crate::rendering::Context;

pub struct ShaderModule {
    context: Arc<Context>,
    handle: vk::ShaderModule,
    shader_kind: shaderc::ShaderKind,
}

impl Drop for ShaderModule {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping shader module");

        unsafe {
            self.context
                .device()
                .destroy_shader_module(self.handle, None);
        }
    }
}

impl ShaderModule {
    pub fn new(
        context: Arc<Context>,
        shader_kind: shaderc::ShaderKind,
        path: PathBuf,
    ) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let mut file = File::open(path.clone()).unwrap_or_else(|_| {
                panic!("failed to open file at {}", path.clone().to_str().unwrap())
            });
            let mut file_string = String::new();
            file.read_to_string(&mut file_string).unwrap();

            let compiler_artifact = context
                .compiler()
                .compile_into_spirv(&file_string, shader_kind, "", "main", None)
                .unwrap();

            let shader_module_create_info =
                vk::ShaderModuleCreateInfo::default().code(compiler_artifact.as_binary());

            let handle = context
                .device()
                .create_shader_module(&shader_module_create_info, None)?;

            Ok(Arc::new(Self {
                context,
                handle,
                shader_kind,
            }))
        }
    }

    pub fn make_shader_stage(&self) -> vk::PipelineShaderStageCreateInfo<'_> {
        vk::PipelineShaderStageCreateInfo::default()
            .stage(match self.shader_kind {
                shaderc::ShaderKind::Vertex => vk::ShaderStageFlags::VERTEX,
                shaderc::ShaderKind::Fragment => vk::ShaderStageFlags::FRAGMENT,
                shaderc::ShaderKind::Compute => vk::ShaderStageFlags::COMPUTE,
                _ => todo!(),
            })
            .module(self.handle)
            .name(c"main")
    }
}
