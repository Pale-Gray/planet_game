use std::{collections::HashMap, sync::Arc};

use ash::vk;

use crate::rendering::{
    Context,
    vulkan::{Image, ImageView, Sampler},
};

pub struct ImageDescriptorInfo {
    index: u32,
    image_view: Arc<ImageView>,
    sampler: Arc<Sampler>,
}

impl ImageDescriptorInfo {
    pub fn new(index: u32, image_view: Arc<ImageView>, sampler: Arc<Sampler>) -> Self {
        Self {
            index,
            image_view,
            sampler,
        }
    }

    pub fn image_view(&self) -> &Arc<ImageView> {
        &self.image_view
    }

    pub fn sampler(&self) -> &Arc<Sampler> {
        &self.sampler
    }

    pub fn index(&self) -> u32 {
        self.index
    }
}

pub struct ImageDescriptorSet {
    context: Arc<Context>,
    handle: vk::DescriptorSet,
    layout: vk::DescriptorSetLayout,
    descriptors: HashMap<String, ImageDescriptorInfo>,
}

impl Drop for ImageDescriptorSet {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping image descriptor set");

        unsafe {
            self.context
                .device()
                .destroy_descriptor_set_layout(self.layout, None);
        }
    }
}

impl ImageDescriptorSet {
    pub fn builder(context: Arc<Context>) -> ImageDescriptorSetBuilder {
        ImageDescriptorSetBuilder::new(context)
    }

    pub fn handle(&self) -> &vk::DescriptorSet {
        &self.handle
    }

    pub fn layout(&self) -> &vk::DescriptorSetLayout {
        &self.layout
    }

    pub fn get_info(&self, name: &str) -> Option<&ImageDescriptorInfo> {
        self.descriptors.get(name)
    }
}

pub struct ImageDescriptorSetBuilder {
    context: Arc<Context>,
    image_views: Vec<(String, Arc<ImageView>)>,
}

impl ImageDescriptorSetBuilder {
    fn new(context: Arc<Context>) -> Self {
        Self {
            context,
            image_views: Vec::new(),
        }
    }

    pub fn add_image(&mut self, name: &str, image: &Arc<Image>) -> &mut Self {
        self.image_views.push((
            String::from(name),
            ImageView::new(self.context.clone(), image).unwrap(),
        ));

        self
    }

    pub fn build(&self) -> Result<Arc<ImageDescriptorSet>, vk::Result> {
        unsafe {
            let descriptor_binding_flags = [vk::DescriptorBindingFlags::VARIABLE_DESCRIPTOR_COUNT];

            let mut layout_binding_flags_create_info =
                vk::DescriptorSetLayoutBindingFlagsCreateInfo::default()
                    .binding_flags(&descriptor_binding_flags);

            let layout_bindings = [vk::DescriptorSetLayoutBinding::default()
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .descriptor_count(self.image_views.len() as u32)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT)];

            let descriptor_set_layout_create_info = vk::DescriptorSetLayoutCreateInfo::default()
                .bindings(&layout_bindings)
                .push_next(&mut layout_binding_flags_create_info);

            let layouts = [self
                .context
                .device()
                .create_descriptor_set_layout(&descriptor_set_layout_create_info, None)?];

            let descriptor_counts = [self.image_views.len() as u32];

            let mut variable_descriptor_count_allocate_info =
                vk::DescriptorSetVariableDescriptorCountAllocateInfo::default()
                    .descriptor_counts(&descriptor_counts);

            let descriptor_set_allocate_info = vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(*self.context.descriptor_pool())
                .set_layouts(&layouts)
                .push_next(&mut variable_descriptor_count_allocate_info);

            let handle = *self
                .context
                .device()
                .allocate_descriptor_sets(&descriptor_set_allocate_info)?
                .first()
                .unwrap();

            let mut descriptors = Vec::new();
            let mut descriptor_infos = HashMap::new();

            for (index, (name, image_view)) in self.image_views.iter().enumerate() {
                let descriptor_info = ImageDescriptorInfo::new(
                    index as u32,
                    image_view.clone(),
                    Sampler::new(
                        self.context.clone(),
                        vk::Filter::NEAREST,
                        vk::Filter::NEAREST,
                        vk::SamplerMipmapMode::LINEAR,
                    )?,
                );

                descriptors.push(
                    vk::DescriptorImageInfo::default()
                        .image_view(*descriptor_info.image_view.handle())
                        .sampler(*descriptor_info.sampler.handle())
                        .image_layout(vk::ImageLayout::GENERAL),
                );

                descriptor_infos.insert(String::from(name), descriptor_info);
            }

            let write_descriptor_sets = [vk::WriteDescriptorSet::default()
                .dst_set(handle)
                .dst_binding(0)
                .descriptor_count(descriptors.len() as u32)
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .image_info(&descriptors)];

            self.context
                .device()
                .update_descriptor_sets(&write_descriptor_sets, &[]);

            Ok(Arc::new(ImageDescriptorSet {
                context: self.context.clone(),
                layout: layouts[0],
                handle,
                descriptors: descriptor_infos,
            }))
        }
    }
}
