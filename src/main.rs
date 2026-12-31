pub mod util;
pub mod very_crucial_NOT_utilities;
pub mod renderer;
mod events;
mod CzerniceUI;

use crate::renderer::shader::{Shader, SHADERS};
use crate::renderer::ubo::UBO;
use crate::util::generate_foci;
use crate::very_crucial_NOT_utilities::Point;
use glfw::{Action, Context, Key, Modifiers, MouseButton, Window, WindowMode};
use rand::{random, random_range};
use crate::CzerniceUI::CzerniceUIState;
use crate::events::EventSystem;

const WINDOW_WIDTH: u32 = 800;
const WINDOW_HEIGHT: u32 = 600;

const FOCUS_POINT_COUNT: i32 = 30;

struct CzerniceState {
    pub foci: Vec<Point>,
    pub selected_focus_index: Option<usize>,
    pub running: bool,
    pub velocity_display: bool,

    pub e0: f32,
    pub G: f32,
    pub mu: f32,
    pub c: f32,
    pub R: f32,

    pub costam: f32,

    pub ui_state: CzerniceUIState
}

impl CzerniceState {
    pub fn new(window: &mut Window) -> Self {
        Self {
            foci: generate_foci(FOCUS_POINT_COUNT),
            selected_focus_index: None,
            running: true,
            velocity_display: false,
            
            e0: 0.01,
            G: 0.08,
            mu: 0.5,
            c: 0.6,
            R: 0.2,
            
            costam: 20.0,

            ui_state: CzerniceUIState::new(window),
        }
    }
}

fn main() {
    // region GLFW/ImGui/OpenGL init
    let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();

    glfw.default_window_hints();
    glfw.window_hint(glfw::WindowHint::ContextVersion(4, 6));
    glfw.window_hint(glfw::WindowHint::OpenGlProfile(
        glfw::OpenGlProfileHint::Core,
    ));

    let (mut window, events) = glfw
        .create_window(WINDOW_WIDTH, WINDOW_HEIGHT, "CzerniceGL", WindowMode::Windowed)
        .expect("fuck you kys retardxc");

    window.make_current();
    window.set_all_polling(true);
    
    gl::load_with(|s| {
        window.get_proc_address(s)
            .map_or(std::ptr::null(), |p| p as *const _)
    });

    unsafe {
        window.set_framebuffer_size_callback(|arg0: &mut Window, arg1: i32, arg2: i32| {
            gl::Viewport(0, 0, arg1, arg2)
        })
    }
    // endregion
    
    let mut state = CzerniceState::new(&mut window);

    let mut events: EventSystem<CzerniceState> = EventSystem::new(events);
    events.subscribe(|state, event| state.ui_state.on_event(event));

    let shader = Shader::new(
        "main",
        include_str!("../shaders/main.vsh"),
        include_str!("../shaders/main.fsh")
    );

    let mut vao = 0;
    let ubo = UBO::new(0, &state.foci);

    let seed = random::<f32>();

    unsafe {
        gl::GenVertexArrays(1, &mut vao);
    }

    let mut old_mouse_x = 0.0;
    let mut old_mouse_y = 0.0;

    while !window.should_close() {
        let size = window.get_framebuffer_size();
        if size.0 == 0 || size.1 == 0 {
            glfw.wait_events();
            continue;
        }

        let czernice_factor = [1.0 / window.get_framebuffer_size().0 as f32, 1.0 / window.get_framebuffer_size().1 as f32];

        let (mouse_x, mouse_y) = window.get_cursor_pos();
        let true_mouse_x = mouse_x as f32 * czernice_factor[0];
        let true_mouse_y = - mouse_y as f32 * czernice_factor[1] + 1.0;

        let frame = events.poll(&mut state);

        for event in &frame {
            if let glfw::WindowEvent::Key(Key::S, _, Action::Press, mods) = event.raw {
                if mods.contains(Modifiers::Control) {
                    SHADERS.with(|shaders| {
                        for shader in shaders.borrow().iter() {
                            let mut shader = shader.borrow_mut();

                            shader.recreate()
                        }
                    })
                }
            }

            if let glfw::WindowEvent::Key(Key::RightShift, _, Action::Press, _) = event.raw {
                state.ui_state.show_top = !state.ui_state.show_top;
            }
        }

        for event in frame.iter().filter(|event| !event.captured) {
            let event = &event.raw;

            if let glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) = event {
                window.set_should_close(true);
            }

            if let glfw::WindowEvent::Key(Key::C, _, Action::Repeat, _) = event {
                state.costam += 1.0;
            }

            if let glfw::WindowEvent::Key(Key::X, _, Action::Repeat, _) = event {
                state.costam -= 1.0;
            }

            if let glfw::WindowEvent::Key(Key::C, _, Action::Press, _) = event {
                state.costam += 1.0;
            }

            if let glfw::WindowEvent::Key(Key::X, _, Action::Press, _) = event {
                state.costam -= 1.0;
            }

            if let glfw::WindowEvent::Key(Key::R, _, Action::Press, _) = event {
                state.foci = generate_foci(FOCUS_POINT_COUNT);


                println!("foci: {:?}", state.foci)
            }

            if let glfw::WindowEvent::Key(Key::Space, _, Action::Press, _) = event {
                state.running = !state.running;
            }

            if let glfw::WindowEvent::Key(Key::V, _, Action::Press, _) = event {
                state.velocity_display = !state.velocity_display;
            }


            if let glfw::WindowEvent::MouseButton(MouseButton::Button1, Action::Press, _) = event {
                println!("Mouse pos x: {}, y: {}", mouse_x, mouse_y);
                for i in 0..state.foci.len() {
                    let focus = &state.foci[i];
                    let dx = focus.x - true_mouse_x;
                    let dy = focus.y - true_mouse_y;

                    let dist = (dx*dx + dy*dy).sqrt();

                    if dist < 0.05 {
                        state.selected_focus_index = Some(i);
                        break
                    }
                }
            }

            if let glfw::WindowEvent::MouseButton(MouseButton::Button2, Action::Press, _) = event {
                println!("Mouse pos x: {}, y: {}", mouse_x, mouse_y);
                for i in 0..state.foci.len() {
                    let focus = &mut state.foci[i];
                    let dx = focus.x - true_mouse_x;
                    let dy = focus.y - true_mouse_y;

                    let dist = (dx*dx + dy*dy).sqrt();

                    let dc = dist*dist*dist;

                    focus.vx += 0.01 * dx / dc;
                    focus.vy += 0.01 * dy / dc;

                }
            }



            if let glfw::WindowEvent::MouseButton(MouseButton::Left, Action::Release, _) = event {
                println!("Velocity: {}, {}", state.foci[0].vx, state.foci[0].vy);
                if state.selected_focus_index.is_some() {
                    let selected = &mut state.foci[state.selected_focus_index.unwrap()];

                    selected.vx = - old_mouse_x + true_mouse_x;
                    selected.vy = - old_mouse_y + true_mouse_y;
                }
                state.selected_focus_index = None;
            }
        }
        
        if state.running {
            for i in 0..state.foci.len() {

                let mut f_sum_x = 0.0;
                let mut f_sum_y = 0.0;

                let focus = &state.foci[i];

                for j in 0..state.foci.len() {
                    if i == j {continue}

                    let other = &state.foci[j];

                    let dx = other.x - focus.x;
                    let dy = other.y - focus.y;
                    let dist = (dx * dx + dy * dy).sqrt();
                    let d_squared = dist * dist;
                    let d_cubed = d_squared * dist;


                    let rx = - state.e0 * dx / d_cubed;
                    let ry = - state.e0 * dy / d_cubed;

                    let gx = state.G * dx / d_squared;
                    let gy = state.G * dy / d_squared;

                    let fx = rx + gx;
                    let fy = ry + gy;

                    f_sum_x += fx;
                    f_sum_y += fy;
                }

                let rand_x = random_range(-state.R..state.R);
                let rand_y = random_range(-state.R..state.R);

                f_sum_x += rand_x;
                f_sum_y += rand_y;

                let focus = &mut state.foci[i];



                let c_angle = (0.5 - focus.y).atan2(0.5 - focus.x);

                let cx = state.c * c_angle.cos();
                let cy = state.c * c_angle.sin();

                f_sum_x += cx;
                f_sum_y += cy;

                focus.vx += 0.02 * (f_sum_x) * czernice_factor[0];
                focus.vy += 0.02 * (f_sum_y) * czernice_factor[1];

                let v_mag = (focus.vx * focus.vx + focus.vy * focus.vy).sqrt();

                focus.vx /= (1.0 + state.mu * v_mag);
                focus.vy /= (1.0 + state.mu * v_mag);


                focus.update()
            }
        }

        if state.selected_focus_index.is_some() {
            let selected = &mut state.foci[state.selected_focus_index.unwrap()];
            selected.x = true_mouse_x;
            selected.y = true_mouse_y;
        }
        
        ubo.upload(&state.foci);
        
        unsafe {
            gl::ClearColor(0.5, 0.3, 0.6, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);

            let shader = shader.borrow();
            shader.bind();
            shader.uniform1f("costam", state.costam);
            shader.uniform1f("seed", seed);
            shader.uniform1i("velocityDisplay", state.velocity_display.into());
            gl::BindVertexArray(vao);
            gl::DrawArrays(gl::TRIANGLES, 0, 6);
            gl::BindVertexArray(0);
            gl::UseProgram(0);
        }

        let mut ui = std::mem::replace(
            &mut state.ui_state,
            CzerniceUIState::new(&mut window),
        );
        ui.render(&window, glfw.get_time(), &mut state);
        state.ui_state = ui;

        old_mouse_x = true_mouse_x;
        old_mouse_y = true_mouse_y;

        window.swap_buffers();
        glfw.poll_events();
    }
}

pub trait Bindable {
    fn bind(&self);
    fn unbind(&self);
}
