mod camera;
mod pipeline;

use camera::Camera;
use pipeline::Pipeline;

use iced::wgpu;
use pipeline::model;

use iced::mouse;
use iced::widget::shader::{self, Viewport};
use iced::{Color, Rectangle};

use glam::Vec3;

#[derive(Clone, Default)]
pub struct Scene {
    pub cubes: Vec<model::Cube>,
    pub camera: Camera,
    pub light_color: Color,
}

impl Scene {
    pub fn new() -> Self {
        let mut scene = Self {
            cubes: vec![],
            camera: Camera::default(),
            light_color: Color::WHITE,
        };
        scene.cubes.push(model::Cube::new(Vec3::ZERO));
        scene
    }
}

impl<Message> shader::Program<Message> for Scene {
    type State = ();
    type Primitive = Primitive;

    fn draw(
        &self,
        _state: &Self::State,
        _cursor: mouse::Cursor,
        bounds: Rectangle,
    ) -> Self::Primitive {
        Primitive::new(
            &self.cubes,
            &self.camera,
            bounds,
            self.light_color,
        )
    }
}

/// A collection of `Cube`s that can be rendered.
#[derive(Debug)]
pub struct Primitive {
    cubes: Vec<model::Raw>,
    uniforms: pipeline::Uniforms,
}

impl Primitive {
    pub fn new(cubes: &[model::Cube], camera: &Camera, bounds: Rectangle, light_color: Color) -> Self {
        let uniforms = pipeline::Uniforms::new(camera, bounds, light_color);

        Self {
            cubes: cubes
                .iter()
                .map(model::Raw::from_cube)
                .collect::<Vec<model::Raw>>(),
            uniforms,
        }
    }
}

impl shader::Primitive for Primitive {
    type Pipeline = Pipeline;

    fn prepare(
        &self,
        pipeline: &mut Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _bounds: &Rectangle,
        viewport: &Viewport,
    ) {
        // Upload data to GPU
        pipeline.update(
            device,
            queue,
            viewport.physical_size(),
            &self.uniforms,
            self.cubes.len(),
            &self.cubes,
        );
    }

    fn render(
        &self,
        pipeline: &Pipeline,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        clip_bounds: &Rectangle<u32>,
    ) {
        // Render primitive
        pipeline.render(target, encoder, *clip_bounds, self.cubes.len() as u32);
    }
}

impl shader::Pipeline for Pipeline {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Pipeline {
        Self::new(device, queue, format)
    }
}
