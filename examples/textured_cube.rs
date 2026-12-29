mod utils;

use image::EncodableLayout;
use web_time::Instant;

use posh::{gl, sl, Block, BlockDom, Gl, Sl, Uniform, UniformDom};

const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;

// Shader interface

#[derive(Clone, Copy, Block)]
#[repr(C)]
struct Camera<D: BlockDom> {
    world_to_view: D::Mat4,
    view_to_screen: D::Mat4,
}

#[derive(Clone, Copy, Block)]
#[repr(C)]
struct Vertex<D: BlockDom> {
    pos: D::Vec3,
    tex_coords: D::Vec2,
}

#[derive(Uniform)]
struct Uniforms<D: UniformDom> {
    camera: D::Block<Camera<Sl>>,
    time: D::Block<sl::F32>,
}

// Shader code

fn zxy(v: sl::Vec3) -> sl::Vec3 {
    sl::vec3(v.z, v.x, v.y)
}

fn vertex_shader(uniforms: Uniforms<Sl>, vertex: Vertex<Sl>) -> sl::VsOutput<sl::Vec2> {
    let camera = uniforms.camera;

    let vertex_pos = vertex
        .pos
        .xy()
        .rotate(sl::Vec2::from_angle(uniforms.time))
        .extend(vertex.pos.z);
    let position = camera.view_to_screen * camera.world_to_view * zxy(vertex_pos).extend(1.0);

    sl::VsOutput {
        clip_pos: position,
        interp: vertex.tex_coords,
    }
}

// Host code

struct Demo {
    gl: gl::Context,
    program: gl::Program<(Uniforms<Sl>, sl::ColorSampler2d), Vertex<Sl>>,

    camera: gl::UniformBuffer<Camera<Gl>>,
    time: gl::UniformBuffer<f32>,
    texture: gl::ColorTexture2d<sl::Vec4>,

    vertices: gl::VertexBuffer<Vertex<Gl>>,
    elements: gl::ElementBuffer,

    start_time: Instant,
}

impl Demo {
    pub fn new(gl: gl::Context) -> Result<Self, gl::CreateError> {
        use gl::BufferUsage::*;

        let image = image::load_from_memory(include_bytes!("resources/smile.png"))
            .unwrap()
            .to_rgba8();
        let image = gl::ColorImage::rgba_u8_slice(
            [image.dimensions().0, image.dimensions().1],
            image.as_bytes(),
        );

        Ok(Self {
            gl: gl.clone(),
            program: gl.create_program(vertex_shader, sl::ColorSampler2d::sample)?,
            camera: gl.create_uniform_buffer(Camera::default(), StaticDraw)?,
            time: gl.create_uniform_buffer(0.0, StreamDraw)?,
            texture: gl.create_color_texture_2d_with_mipmap(image)?,
            vertices: gl.create_vertex_buffer(&cube_vertices(), StaticDraw)?,
            elements: gl.create_element_buffer(&cube_elements(), StaticDraw)?,
            start_time: Instant::now(),
        })
    }

    pub fn draw(&mut self) -> Result<(), gl::DrawError> {
        let time = Instant::now().duration_since(self.start_time).as_secs_f32();
        self.time.set(time);

        self.gl.clear(
            gl::Framebuffer::default(),
            gl::ClearParams {
                color: Some([0.1, 0.2, 0.3, 1.0]),
                depth: Some(1.0),
                ..Default::default()
            },
        )?;

        self.program
            .with_uniforms((
                Uniforms {
                    camera: self.camera.as_binding(),
                    time: self.time.as_binding(),
                },
                self.texture.as_color_sampler(gl::Sampler2dParams::linear()),
            ))
            .with_params(gl::DrawParams::new().with_depth_test(gl::Comparison::Less))
            .draw(
                self.vertices
                    .as_vertex_spec(gl::PrimitiveMode::Triangles)
                    .with_element_data(self.elements.as_binding()),
            )?;

        Ok(())
    }
}

// Scene data

impl Default for Camera<Gl> {
    fn default() -> Self {
        Self {
            world_to_view: glam::Mat4::from_translation(glam::Vec3::new(0.0, 0.0, -3.0)).into(),
            view_to_screen: glam::camera::rh::proj::opengl::perspective(
                std::f32::consts::PI / 2.0,
                WIDTH as f32 / HEIGHT as f32,
                1.0,
                10.0,
            )
            .into(),
        }
    }
}

fn cube_vertices() -> Vec<Vertex<Gl>> {
    [
        [0.5, -0.5, -0.5],
        [0.5, -0.5, 0.5],
        [0.5, 0.5, 0.5],
        [0.5, 0.5, -0.5],
        [-0.5, -0.5, -0.5],
        [-0.5, 0.5, -0.5],
        [-0.5, 0.5, 0.5],
        [-0.5, -0.5, 0.5],
        [-0.5, 0.5, -0.5],
        [0.5, 0.5, -0.5],
        [0.5, 0.5, 0.5],
        [-0.5, 0.5, 0.5],
        [-0.5, -0.5, -0.5],
        [-0.5, -0.5, 0.5],
        [0.5, -0.5, 0.5],
        [0.5, -0.5, -0.5],
        [-0.5, -0.5, 0.5],
        [-0.5, 0.5, 0.5],
        [0.5, 0.5, 0.5],
        [0.5, -0.5, 0.5],
        [-0.5, -0.5, -0.5],
        [0.5, -0.5, -0.5],
        [0.5, 0.5, -0.5],
        [-0.5, 0.5, -0.5],
    ]
    .into_iter()
    .enumerate()
    .map(|(i, pos)| Vertex {
        pos: pos.into(),
        tex_coords: [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]][i % 4].into(),
    })
    .collect()
}

fn cube_elements() -> Vec<u32> {
    (0..6u32)
        .flat_map(|face| [0, 1, 2, 0, 2, 3].map(|i| face * 4 + i))
        .collect()
}

// Platform glue

fn main() {
    utils::run_demo("Textured cube", Demo::new, Demo::draw);
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub async fn run() {
    utils::init_wasm().await;

    #[allow(clippy::main_recursion)]
    main();
}
