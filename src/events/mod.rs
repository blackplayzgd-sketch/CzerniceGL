mod egui_input;

pub use egui_input::convert_event;

use glfw::{GlfwReceiver, WindowEvent};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Flow {
    Pass,
    Capture,
}

pub struct Event {
    pub raw: WindowEvent,
    pub captured: bool,
}

type Listener<C> = Box<dyn FnMut(&mut C, &WindowEvent) -> Flow>;

pub struct EventSystem<C> {
    receiver: GlfwReceiver<(f64, WindowEvent)>,
    listeners: Vec<Listener<C>>,
}

impl<C> EventSystem<C> {
    pub fn new(receiver: GlfwReceiver<(f64, WindowEvent)>) -> Self {
        Self {
            receiver,
            listeners: Vec::new(),
        }
    }

    pub fn subscribe(&mut self, listener: impl FnMut(&mut C, &WindowEvent) -> Flow + 'static) {
        self.listeners.push(Box::new(listener));
    }
    
    pub fn poll(&mut self, context: &mut C) -> Vec<Event> {
        let listeners = &mut self.listeners;

        glfw::flush_messages(&self.receiver)
            .map(|(_, raw)| {
                let captured = listeners
                    .iter_mut()
                    .any(|listener| listener(context, &raw) == Flow::Capture);

                Event { raw, captured }
            })
            .collect()
    }
}
