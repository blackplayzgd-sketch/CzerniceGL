use egui::{Event, Key as EguiKey, Modifiers, PointerButton, pos2};
use glfw::{Action, Key, Modifiers as GlfwModifiers, MouseButton, WindowEvent};

pub fn modifiers(mods: GlfwModifiers) -> Modifiers {
    Modifiers {
        alt: mods.contains(GlfwModifiers::Alt),
        ctrl: mods.contains(GlfwModifiers::Control),
        shift: mods.contains(GlfwModifiers::Shift),
        mac_cmd: false,
        command: mods.contains(GlfwModifiers::Control),
    }
}

fn map_key(key: Key) -> Option<EguiKey> {
    Some(match key {
        Key::A => EguiKey::A,
        Key::B => EguiKey::B,
        Key::C => EguiKey::C,
        Key::D => EguiKey::D,
        Key::E => EguiKey::E,
        Key::F => EguiKey::F,
        Key::G => EguiKey::G,
        Key::H => EguiKey::H,
        Key::I => EguiKey::I,
        Key::J => EguiKey::J,
        Key::K => EguiKey::K,
        Key::L => EguiKey::L,
        Key::M => EguiKey::M,
        Key::N => EguiKey::N,
        Key::O => EguiKey::O,
        Key::P => EguiKey::P,
        Key::Q => EguiKey::Q,
        Key::R => EguiKey::R,
        Key::S => EguiKey::S,
        Key::T => EguiKey::T,
        Key::U => EguiKey::U,
        Key::V => EguiKey::V,
        Key::W => EguiKey::W,
        Key::X => EguiKey::X,
        Key::Y => EguiKey::Y,
        Key::Z => EguiKey::Z,

        Key::Escape => EguiKey::Escape,
        Key::Enter => EguiKey::Enter,
        Key::Tab => EguiKey::Tab,
        Key::Backspace => EguiKey::Backspace,
        Key::Space => EguiKey::Space,
        Key::Insert => EguiKey::Insert,
        Key::Delete => EguiKey::Delete,
        Key::Home => EguiKey::Home,
        Key::End => EguiKey::End,
        Key::PageUp => EguiKey::PageUp,
        Key::PageDown => EguiKey::PageDown,

        Key::Left => EguiKey::ArrowLeft,
        Key::Right => EguiKey::ArrowRight,
        Key::Up => EguiKey::ArrowUp,
        Key::Down => EguiKey::ArrowDown,

        Key::Minus => EguiKey::Minus,
        Key::Equal => EguiKey::Equals,

        _ => return None,
    })
}

pub fn convert_event(
    event: WindowEvent,
    cursor: (f64, f64),
) -> Vec<Event> {
    let mut result = Vec::new();

    match event {
        WindowEvent::CursorPos(x, y) => {
            result.push(Event::PointerMoved(pos2(x as f32, y as f32)));
        }

        WindowEvent::MouseButton(button, action, mods) => {
            let button = match button {
                MouseButton::Button1 => PointerButton::Primary,
                MouseButton::Button2 => PointerButton::Secondary,
                MouseButton::Button3 => PointerButton::Middle,
                _ => return result,
            };

            result.push(Event::PointerButton {
                pos: pos2(cursor.0 as f32, cursor.1 as f32),
                button,
                pressed: action == Action::Press,
                modifiers: modifiers(mods),
            });
        }

        WindowEvent::Scroll(x, y) => {
            result.push(Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(x as f32, y as f32 * 50.0),
                modifiers: Modifiers::NONE,
            });
        }

        WindowEvent::Key(key, _, action, mods) => {
            if let Some(key) = map_key(key) {
                if action != Action::Repeat || true {
                    result.push(Event::Key {
                        key,
                        physical_key: None,
                        pressed: action != Action::Release,
                        repeat: action == Action::Repeat,
                        modifiers: modifiers(mods),
                    });
                }
            }
        }

        WindowEvent::Char(character) => {
            result.push(Event::Text(character.to_string()));
        }

        _ => {}
    }

    result
}