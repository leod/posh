use posh::gl;

#[cfg(target_family = "wasm")]
pub fn run_demo<Demo: 'static>(
    demo_name: &str,
    demo_new: fn(gl::Context) -> Result<Demo, gl::CreateError>,
    demo_draw: fn(&mut Demo) -> Result<(), gl::DrawError>,
) {
    use wasm_bindgen::JsCast;
    use winit::{
        application::ApplicationHandler,
        dpi::LogicalSize,
        event::WindowEvent,
        event_loop::{ActiveEventLoop, EventLoop},
        platform::web::{EventLoopExtWebSys, WindowAttributesExtWebSys, WindowExtWebSys},
        window::{Window, WindowId},
    };

    struct App<Demo> {
        title: String,
        demo_new: fn(gl::Context) -> Result<Demo, gl::CreateError>,
        demo_draw: fn(&mut Demo) -> Result<(), gl::DrawError>,
        state: Option<(Window, Demo)>,
    }

    impl<Demo> ApplicationHandler for App<Demo> {
        fn resumed(&mut self, event_loop: &ActiveEventLoop) {
            if let Some((window, _)) = &self.state {
                window.request_redraw();
                return;
            }

            let attributes = Window::default_attributes()
                .with_title(&self.title)
                .with_inner_size(LogicalSize::new(400.0, 200.0))
                .with_append(true);

            let window = event_loop.create_window(attributes).unwrap();

            let canvas = window.canvas().unwrap();

            let webgl2_context = canvas
                .get_context("webgl2")
                .unwrap()
                .unwrap()
                .dyn_into::<web_sys::WebGl2RenderingContext>()
                .unwrap();

            let gl = glow::Context::from_webgl2_context(webgl2_context);
            let gl = gl::Context::new(gl).unwrap();

            let demo = (self.demo_new)(gl).unwrap();

            window.request_redraw();
            self.state = Some((window, demo));
        }

        fn window_event(
            &mut self,
            event_loop: &ActiveEventLoop,
            window_id: WindowId,
            event: WindowEvent,
        ) {
            let Some((window, demo)) = &mut self.state else {
                return;
            };

            if window_id != window.id() {
                return;
            }

            match event {
                WindowEvent::CloseRequested => event_loop.exit(),
                WindowEvent::RedrawRequested => {
                    (self.demo_draw)(demo).unwrap();
                    window.request_redraw();
                }
                _ => (),
            }
        }
    }

    let event_loop = EventLoop::new().unwrap();

    event_loop.spawn_app(App {
        title: format!("posh demo: {demo_name}"),
        demo_new,
        demo_draw,
        state: None,
    });
}

#[cfg(not(target_family = "wasm"))]
pub fn run_demo<Demo: 'static>(
    demo_name: &str,
    demo_new: fn(gl::Context) -> Result<Demo, gl::CreateError>,
    demo_draw: fn(&mut Demo) -> Result<(), gl::DrawError>,
) {
    simple_logger::init().unwrap();

    let sdl = sdl2::init().unwrap();
    let video = sdl.video().unwrap();

    let gl_attr = video.gl_attr();
    gl_attr.set_context_profile(sdl2::video::GLProfile::Core);
    gl_attr.set_context_version(3, 0);

    let window = video
        .window(&format!("posh demo: {demo_name}"), 1024, 768)
        .opengl()
        .build()
        .unwrap();

    let _gl_context = window.gl_create_context().unwrap();
    let gl = unsafe {
        glow::Context::from_loader_function(|s| video.gl_get_proc_address(s) as *const _)
    };
    let gl = gl::Context::new(gl).unwrap();
    let mut demo = demo_new(gl).unwrap();

    let mut event_loop = sdl.event_pump().unwrap();

    loop {
        for event in event_loop.poll_iter() {
            use sdl2::event::Event::*;

            if let Quit { .. } = event {
                return;
            }
        }

        demo_draw(&mut demo).unwrap();
        window.gl_swap_window();
    }
}

#[cfg(target_family = "wasm")]
pub async fn init_wasm() {
    use wasm_bindgen_futures::JsFuture;

    console_log::init_with_level(log::Level::Debug).expect("error initializing logger");

    // Orientation locking seems to be a new feature, so this might not work on
    // many (any?) devices.
    match web_sys::window()
        .unwrap()
        .screen()
        .unwrap()
        .orientation()
        .lock(web_sys::OrientationLockType::Landscape)
    {
        Ok(promise) => {
            let result = JsFuture::from(promise).await;
            if let Err(error) = result {
                log::info!("Failed to lock orientation: {:?}", error);
            }
        }
        Err(error) => {
            log::info!("Failed to create lock promise: {:?}", error);
        }
    }
}

#[allow(dead_code)]
fn main() {}
