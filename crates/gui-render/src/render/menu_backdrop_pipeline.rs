pub(super) struct Pipelines {
    pub resolve: wgpu::RenderPipeline,
    pub blur: wgpu::RenderPipeline,
}

impl Pipelines {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, samples: u32) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("datum-menu-backdrop"),
            source: wgpu::ShaderSource::Wgsl(include_str!("menu_backdrop.wgsl").into()),
        });
        let make = |label, vertex, fragment, multisampled, binding, count| {
            let group = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled,
                    },
                    count: None,
                }],
            });
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: &[&group],
                immediate_size: 0,
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label), layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module, entry_point: Some(vertex),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: 64, step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4],
                    }],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module, entry_point: Some(fragment),
                    targets: &[Some(wgpu::ColorTargetState {
                        format, blend: None, write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(), depth_stencil: None,
                multisample: wgpu::MultisampleState { count, ..Default::default() },
                multiview_mask: None, cache: None,
            })
        };
        Self {
            resolve: make("datum-menu-resolve", "vs_crop", "fs_crop", true, 0, 1),
            blur: make("datum-menu-blur", "vs_card", "fs_card", false, 1, samples),
        }
    }
}
