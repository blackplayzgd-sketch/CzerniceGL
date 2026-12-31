use crate::events::{convert_event, Flow};
use egui::Context;
use egui_glow::Painter;
use glfw::{Action, Window, WindowEvent};
use crate::{CzerniceState, FOCUS_POINT_COUNT};
use crate::renderer::shader::{Shader, SHADERS, ShaderRef};
use crate::util::generate_foci;

pub struct CzerniceUIState {
    pub show_top: bool,
    pub control_visible: bool,
    pub shader_edit: Option<ShaderRef>,
    pub editing_shader: bool,

    egui_ctx: Context,
    painter: Painter,
    input: egui::RawInput,
    cursor: (f64, f64),
}

impl CzerniceUIState {
    pub fn new(window: &mut Window) -> Self {
        let egui_ctx = Context::default();

        let glow_context = unsafe {
            glow::Context::from_loader_function(|s| {
                window.get_proc_address(s)
                    .map_or(std::ptr::null(), |f| f as *const _)
            })
        };

        let glow_context = std::sync::Arc::new(glow_context);

        let painter = Painter::new(
            glow_context,
            "",
            None,
            false,
        ).expect("Failed to initialize egui OpenGL painter");

        Self {
            show_top: false,
            control_visible: false,
            shader_edit: None,
            editing_shader: false,

            egui_ctx,
            painter,
            input: egui::RawInput::default(),
            cursor: window.get_cursor_pos(),
        }
    }

    pub fn on_event(&mut self, event: &WindowEvent) -> Flow {
        if let WindowEvent::CursorPos(x, y) = *event {
            self.cursor = (x, y);
        }

        let zoom = self.egui_ctx.zoom_factor();
        let cursor = (self.cursor.0 / zoom as f64, self.cursor.1 / zoom as f64);

        for mut converted in convert_event(event.clone(), cursor) {
            if let egui::Event::PointerMoved(pos) = &mut converted {
                *pos = (pos.to_vec2() / zoom).to_pos2();
            }
            self.input.events.push(converted);
        }

        let captured = match event {
            WindowEvent::Key(_, _, Action::Press | Action::Repeat, _) | WindowEvent::Char(_) => {
                self.egui_ctx.wants_keyboard_input()
            }
            WindowEvent::MouseButton(_, Action::Press, _) | WindowEvent::Scroll(..) => {
                self.egui_ctx.wants_pointer_input()
            }
            _ => false,
        };

        if captured { Flow::Capture } else { Flow::Pass }
    }

    pub fn render(&mut self, window: &Window, time: f64, state: &mut CzerniceState) {
        let (width, height) = window.get_size();
        let (fb_width, fb_height) = window.get_framebuffer_size();

        let native_scale = fb_width as f32 / width as f32;
        let zoom = self.egui_ctx.zoom_factor();

        let mut input = std::mem::take(&mut self.input);
        input.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width as f32, height as f32) / zoom,
        ));
        input.time = Some(time);
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(native_scale);

        let output = self.egui_ctx.run(input, |ctx| {
            if self.show_top {
                egui::TopBottomPanel::top("panel").show(ctx, |ui| {
                    egui::MenuBar::new().ui(ui, |ui| {
                        ui.menu_button("Main", |ui| {
                            if ui.button("Open Control Center").clicked() {
                                self.control_visible = true;
                            }
                        });

                        ui.menu_button("Shader Editor", |ui| {
                            SHADERS.with(|shaders| {
                                for shader in shaders.borrow().iter() {
                                    if ui.button(shader.borrow().name).clicked() {
                                        self.shader_edit = Some(shader.clone());
                                        self.editing_shader = true;
                                    }
                                }
                            })
                        })
                    });
                });
            }

            if let Some(shader) = &self.shader_edit {
                let mut shader = shader.borrow_mut();
                let screen = ctx.screen_rect();
                let max_w = (screen.width() - 32.0).max(240.0);
                let max_h = (screen.height() - 50.0).max(200.0);

                egui::Window::new(format!("Shader Editor {}", shader.name))
                    .id(egui::Id::new(("shader_editor", &shader.name)))
                    .default_size([600.0_f32.min(max_w), 400.0_f32.min(max_h)])
                    .default_pos(screen.center() - egui::vec2(300.0, 200.0))
                    .resizable(true)
                    .max_size([max_w, max_h])
                    .constrain_to(screen.shrink(16.0))
                    .vscroll(true)
                    .open(&mut self.editing_shader)
                    .show(ctx, |ui| {
                        let shader_name = shader.name;
                        let section_max_h = (ctx.screen_rect().height() * 0.35).clamp(120.0, 320.0);

                        let draw_stage = |ui: &mut egui::Ui,
                                          title: &str,
                                          ext: &str,
                                          source: &mut String,
                                          scroll_id: &str,
                                          editor_id: &str,
                                          auto_open: bool| {
                            egui::CollapsingHeader::new(title)
                                .default_open(auto_open)
                                .show(ui, |ui| {
                                    ui.label(format!("{shader_name}.{ext}"));
                                    ui.separator();

                                    let mut theme = egui_extras::syntax_highlighting::CodeTheme::from_memory(
                                        ui.ctx(),
                                        ui.style(),
                                    );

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
                                            "glsl",
                                        );
                                        job.wrap.max_width = wrap_width.max(1.0);
                                        ui.fonts(|fonts| fonts.layout_job(job))
                                    };

                                    egui::ScrollArea::both()
                                        .id_salt(scroll_id)
                                        .max_height(section_max_h)
                                        .auto_shrink([false, false])
                                        .show(ui, |ui| {
                                            let _output = egui::TextEdit::multiline(source)
                                                .id_salt(editor_id)
                                                .font(egui::TextStyle::Monospace)
                                                .code_editor()
                                                .desired_width(f32::INFINITY)
                                                .desired_rows(12)
                                                .layouter(&mut layouter)
                                                .show(ui);
                                        });
                                });
                        };

                        draw_stage(ui, "Fragment Shader Editor", "fsh", &mut shader.fsh, "fsh_scroll", "fsh_editor", true);
                        ui.add_space(6.0);
                        draw_stage(ui, "Vertex Shader Editor", "vsh", &mut shader.vtx, "vsh_scroll", "vsh_editor", false);
                    });
            }

            if !self.editing_shader {
                self.shader_edit = None;
            }

            if self.control_visible {
                egui::Window::new("CzerniceControl Center")
                    .default_size([300.0, 200.0])
                    .resizable(true)
                    .open(&mut self.control_visible)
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
            }
        });

        let primitives = self.egui_ctx.tessellate(
            output.shapes,
            output.pixels_per_point,
        );

        self.painter.paint_and_update_textures(
            [fb_width as u32, fb_height as u32],
            output.pixels_per_point,
            &primitives,
            &output.textures_delta,
        );
    }
}

impl Drop for CzerniceUIState {
    fn drop(&mut self) {
        self.painter.destroy();
    }
}
