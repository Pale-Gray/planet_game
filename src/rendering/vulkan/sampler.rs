use std::sync::Arc;

use ash::vk;

use crate::rendering::Context;

pub struct Sampler {
    context: Arc<Context>,
    handle: vk::Sampler,
}

impl Drop for Sampler {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping sampler");
        
        unsafe {
            self.context.device().destroy_sampler(self.handle, None);
        }
    }
}

impl Sampler {
    pub fn new(context: Arc<Context>, min_filter: vk::Filter, mag_filter: vk::Filter, mipmap_mode: vk::SamplerMipmapMode) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let sampler_create_info = vk::SamplerCreateInfo::default()
                .mag_filter(mag_filter)
                .min_filter(min_filter)
                .mipmap_mode(mipmap_mode)
                .max_lod(1.0);
            
            let handle = context.device().create_sampler(&sampler_create_info, None)?;
            
            Ok(Arc::new(Self {
                context,
                handle,
            }))
        }
    }
    
    pub fn handle(&self) -> &vk::Sampler {
        &self.handle
    }
}
