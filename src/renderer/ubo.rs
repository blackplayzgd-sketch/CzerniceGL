use std::marker::PhantomData;
use crate::renderer::data::GpuPuttable;
use gl::types::{GLsizeiptr, GLuint};

pub struct UBO<T>
where
    T: GpuPuttable,
{
    id: GLuint,
    size: usize,
    _marker: PhantomData<T>
}

impl<T> UBO<T> where T: GpuPuttable {
    pub fn new(binding: GLuint, data: &Vec<T>) -> Self {
        unsafe {
            let mut ubo = 0;
            gl::GenBuffers(1, &mut ubo);

            let s: UBO<T> = Self {
                id: ubo,
                size: data.len() * T::stride(),
                _marker: PhantomData
            };

            s.bind(binding);
            gl::BufferData(gl::UNIFORM_BUFFER, s.size as GLsizeiptr, data.as_ptr() as *const _, gl::STREAM_DRAW);

            s
        }
    }

    pub fn bind(&self, binding: GLuint) {
        unsafe {
            gl::BindBuffer(gl::UNIFORM_BUFFER, self.id);
            gl::BindBufferBase(gl::UNIFORM_BUFFER, binding, self.id);
        }
    }

    pub fn upload(&self, data: &Vec<T>) {
        let dl = data.len() * T::stride();
        if dl > self.size {
            panic!("Buffer overflow when uploading. Max size: {}, provided: {}",  self.size, dl)
        }

        unsafe {
            gl::BufferSubData(gl::UNIFORM_BUFFER, 0, dl as GLsizeiptr, data.as_ptr() as *const _);
        }
    }
}