mod utils;

use posh::{gl, sl, Block, BlockDom, Gl, Sl, VsDom, VsInterface};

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
struct Instance<D: BlockDom> {
    model_to_view: D::Mat4,
    color: D::Vec3,
}

#[derive(Copy, Clone, VsInterface)]
struct VsInput<D: VsDom> {
    instance: D::Block<Instance<Sl>>,
    model_pos: D::Block<sl::Vec3>,
}

// Shader code

fn vertex_shader(camera: Camera<Sl>, vertex: VsInput<Sl>) -> sl::VsOutput<sl::Vec3> {
    sl::VsOutput {
        clip_pos: camera.view_to_screen
            * camera.world_to_view
            * vertex.instance.model_to_view
            * vertex.model_pos.extend(1.0),
        interp: vertex.instance.color,
    }
}

fn fragment_shader(color: sl::Vec3) -> sl::Vec4 {
    color.extend(1.0)
}

// Host code

struct Demo {
    gl: gl::Context,
    program: gl::Program<Camera<Sl>, VsInput<Sl>>,

    camera: gl::UniformBuffer<Camera<Gl>>,

    instances: gl::VertexBuffer<Instance<Gl>>,
    teapot: gl::VertexBuffer<gl::Vec3>,
}

impl Demo {
    pub fn new(gl: gl::Context) -> Result<Self, gl::CreateError> {
        use gl::BufferUsage::*;

        Ok(Self {
            gl: gl.clone(),
            program: gl.create_program(vertex_shader, fragment_shader)?,
            camera: gl.create_uniform_buffer(Camera::default(), StaticDraw)?,
            instances: gl.create_vertex_buffer(&instances(0.0), StaticDraw)?,
            teapot: gl.create_vertex_buffer(&teapot_positions(), StaticDraw)?,
        })
    }

    pub fn draw(&mut self) -> Result<(), gl::DrawError> {
        self.gl.clear(
            gl::Framebuffer::default(),
            gl::ClearParams {
                color: Some([0.1, 0.2, 0.3, 1.0]),
                depth: Some(1.0),
                ..Default::default()
            },
        )?;

        self.program
            .with_uniforms(self.camera.as_binding())
            .with_params(gl::DrawParams::new().with_depth_test(gl::Comparison::Less))
            .draw(
                gl::VertexSpec::new(gl::PrimitiveMode::Triangles).with_vertex_data(VsInput {
                    instance: self.instances.as_binding().with_instancing(),
                    model_pos: self.teapot.as_binding(),
                }),
            )?;

        Ok(())
    }
}

// Platform glue

fn main() {
    utils::run_demo("Instancing", Demo::new, Demo::draw);
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub async fn run() {
    utils::init_wasm().await;

    #[allow(clippy::main_recursion)]
    main();
}

// Scene data

impl Default for Camera<Gl> {
    fn default() -> Self {
        Self {
            world_to_view: glam::camera::rh::view::look_at_mat4(
                glam::Vec3::new(-20.0, -20.0, -20.0),
                glam::Vec3::ZERO,
                glam::Vec3::NEG_Y,
            )
            .into(),
            view_to_screen: glam::camera::rh::proj::opengl::perspective(
                std::f32::consts::PI / 2.0,
                WIDTH as f32 / HEIGHT as f32,
                1.0,
                500.0,
            )
            .into(),
        }
    }
}

fn instances(_time: f32) -> Vec<Instance<Gl>> {
    (0..10)
        .flat_map(|x| {
            (0..10).flat_map(move |y| {
                (0..10).map(move |z| {
                    let world_pos = glam::uvec3(x, y, z).as_vec3() * 10.;
                    let model_to_view = glam::Mat4::from_translation(world_pos);
                    let color = glam::uvec3(x, 10 - y, z).as_vec3() / 10.0;

                    Instance {
                        model_to_view: model_to_view.into(),
                        color: color.into(),
                    }
                })
            })
        })
        .collect()
}

fn teapot_positions() -> Vec<gl::Vec3> {
    include_str!("resources/teapot.csv")
        .lines()
        .map(|line| {
            let cols = line.split(",").collect::<Vec<_>>();
            assert_eq!(cols.len(), 3);

            [
                cols[0].parse().unwrap(),
                cols[1].parse().unwrap(),
                cols[2].parse().unwrap(),
            ]
            .into()
        })
        .collect()
}
