pub mod util;
pub mod very_crucial_NOT_utilities;
pub mod renderer;
mod egui_input;

use crate::renderer::shader::Shader;
use crate::renderer::ubo::UBO;
use crate::util::generate_foci;
use crate::very_crucial_NOT_utilities::Point;
use glfw::{Action, Context, Key, Modifiers, MouseButton, Window, WindowMode};
use imgui::Condition::Always;
use rand::{random, random_range};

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
}

impl CzerniceState {
    pub fn new() -> Self {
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
        }
    }
}

fn main() {
    // region GLFW/ImGui/OpenGL init
    let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();
    let mut imgui = imgui::Context::create();

    glfw.default_window_hints();
    glfw.window_hint(glfw::WindowHint::ContextVersion(4, 6));
    glfw.window_hint(glfw::WindowHint::OpenGlProfile(
        glfw::OpenGlProfileHint::Core,
    ));

    let (mut window, events) = glfw
        .create_window(WINDOW_WIDTH, WINDOW_HEIGHT, "CzerniceGL", WindowMode::Windowed)
        .expect("fuck you kys retardxc");

    window.make_current();
    window.set_key_polling(true);
    window.set_mouse_button_polling(true);
    window.set_cursor_pos_polling(true);

    window.set_all_polling(true);
    
    gl::load_with(|s| {
        window.get_proc_address(s)
            .map_or(std::ptr::null(), |p| p as *const _)
    });

    let egui_ctx = egui::Context::default();

    let glow_context = unsafe {
        glow::Context::from_loader_function(|s| {
            window.get_proc_address(s)
                .map_or(std::ptr::null(), |f| f as *const _)
        })
    };

    let glow_context = std::sync::Arc::new(glow_context);

    let mut painter = egui_glow::Painter::new(
        glow_context,
        "",
        None,
        false,
    ).expect("Failed to initialize egui OpenGL painter");

    unsafe {
        window.set_framebuffer_size_callback(|arg0: &mut Window, arg1: i32, arg2: i32| {
            gl::Viewport(0, 0, arg1, arg2)
        })
    }
    // endregion
    
    let mut state = CzerniceState::new();

    let mut shader = Shader::new(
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
        if size.0 == 0 || size.1 == 0 { continue };

        let czernice_factor = [1.0 / window.get_framebuffer_size().0 as f32, 1.0 / window.get_framebuffer_size().1 as f32];

        let (mouse_x, mouse_y) = window.get_cursor_pos();
        let true_mouse_x = mouse_x as f32 * czernice_factor[0];
        let true_mouse_y = - mouse_y as f32 * czernice_factor[1] + 1.0;

        let mut input = egui::RawInput::default();

        let window_size = window.get_size();
        let framebuffer_size = window.get_framebuffer_size();
        let scale = window.get_content_scale().0;

        input.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(
                window_size.0 as f32,
                window_size.1 as f32,
            ),
        ));

        input.time = Some(glfw.get_time());

        let cursor = window.get_cursor_pos();

        for (_, event) in glfw::flush_messages(&events) {
            if let glfw::WindowEvent::Key(Key::S, _, Action::Press, mods) = event {
                if mods.contains(Modifiers::Control) {
                    shader.recreate()
                }
            }

            input.events.extend(
                egui_input::convert_event(event.clone(), cursor)
            );

            if egui_ctx.wants_pointer_input() || egui_ctx.wants_keyboard_input() {
                continue;
            }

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


            if let glfw::WindowEvent::MouseButton(MouseButton::Button1, Action::Press, _)= event {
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

            if let glfw::WindowEvent::MouseButton(MouseButton::Button2, Action::Press, _)= event {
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

            shader.bind();
            shader.uniform1f("costam", state.costam);
            shader.uniform1f("seed", seed);
            shader.uniform1i("velocityDisplay", state.velocity_display.into());
            gl::BindVertexArray(vao);
            gl::DrawArrays(gl::TRIANGLES, 0, 6);
            gl::BindVertexArray(0);
            gl::UseProgram(0);
        }

        let output = egui_ctx.run(input, |ctx| {
            egui::Window::new("CzerniceControl Center")
                .default_size([300.0, 200.0])
                .resizable(true)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.heading("CzerniceGL");

                            ui.separator();

                            ui.label("Simulation controls");

                            ui.checkbox(&mut state.running, "Running");
                            ui.checkbox(&mut state.velocity_display, "Velocity display");

                            ui.separator();

                            egui::CollapsingHeader::new("Shader Editor")
                                .default_open(true)
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label("main.fsh");
                                        // Optional: add a "Recompile" button or status badge here
                                    });

                                    ui.separator();

                                    let mut theme = egui_extras::syntax_highlighting::CodeTheme::from_memory(
                                        ui.ctx(),
                                        ui.style(),
                                    );
                                    // Optional: let the user toggle dark/light code theme
                                    ui.collapsing("Theme", |ui| {
                                        theme.ui(ui);
                                        theme.clone().store_in_memory(ui.ctx());
                                    });

                                    let mut layouter = |ui: &egui::Ui,
                                                        text: &dyn egui::TextBuffer,
                                                        wrap_width: f32| {
                                        let mut job = egui_extras::syntax_highlighting::highlight(
                                            ui.ctx(),
                                            ui.style(),
                                            &theme,
                                            text.as_str(),
                                            "glsl", // works properly with `syntect` enabled
                                        );
                                        job.wrap.max_width = wrap_width;
                                        ui.fonts(|fonts| fonts.layout_job(job))
                                    };

                                    egui::ScrollArea::vertical()
                                        .id_salt("main_fsh_scroll")
                                        .max_height(350.0)
                                        .show(ui, |ui| {
                                            let output = egui::TextEdit::multiline(&mut shader.fsh)
                                                .id_salt("main_fsh_editor")
                                                .font(egui::TextStyle::Monospace)
                                                .code_editor()
                                                .desired_width(f32::INFINITY)
                                                .desired_rows(20)
                                                .layouter(&mut layouter)
                                                .show(ui);

                                            // Optional: show cursor line/col or trigger hot-reload on edits
                                            if output.response.changed() {
                                                // mark shader dirty / recompile
                                            }
                                        });
                                });

                            ui.add(
                                egui::Slider::new(&mut state.e0, 0.0..=1.0)
                                    .text("e0")
                            );

                            ui.add(
                                egui::Slider::new(&mut state.G, 0.0..=1.0)
                                    .text("G")
                            );

                            ui.add(
                                egui::Slider::new(&mut state.mu, 0.0..=2.0)
                                    .text("mu")
                            );

                            ui.add(
                                egui::Slider::new(&mut state.c, 0.0..=2.0)
                                    .text("c")
                            );

                            ui.add(
                                egui::Slider::new(&mut state.R, 0.0..=1.0)
                                    .text("R")
                            );

                            ui.add(
                                egui::Slider::new(&mut state.costam, 0.0..=100.0)
                                    .text("costam")
                            );

                            ui.separator();

                            if ui.button("Regenerate foci").clicked() {
                                state.foci = generate_foci(FOCUS_POINT_COUNT);
                            }

                            ui.label(format!("Focus count: {}", state.foci.len()));

                            if let Some(index) = state.selected_focus_index {
                                ui.label(format!("Selected focus: {}", index));
                            }
                        })
                });
        });

        let primitives = egui_ctx.tessellate(
            output.shapes,
            output.pixels_per_point,
        );

        painter.paint_and_update_textures(
            [
                framebuffer_size.0 as u32,
                framebuffer_size.1 as u32,
            ],
            scale,
            &primitives,
            &output.textures_delta,
        );
        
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
