use std::ffi::{CStr, CString};
use gl::types::GLuint;
use crate::Bindable;

pub struct Shader {
    pub id: u32,
}

impl Shader {
    pub fn new(vertex_source: &str, fragment_source: &str) -> Shader {
        let program;

        unsafe {
            let vsh = gl::CreateShader(gl::VERTEX_SHADER);
            let fsh = gl::CreateShader(gl::FRAGMENT_SHADER);

            let vss = CString::new(vertex_source).unwrap();
            let fss = CString::new(fragment_source).unwrap();
            gl::ShaderSource(vsh, 1, &vss.as_ptr(), std::ptr::null());
            gl::ShaderSource(fsh, 1, &fss.as_ptr(), std::ptr::null());
            gl::CompileShader(vsh);
            gl::CompileShader(fsh);

            Self::check_shader(vsh);
            Self::check_shader(fsh);

            program = gl::CreateProgram();
            gl::AttachShader(program, vsh);
            gl::AttachShader(program, fsh);
            gl::LinkProgram(program);

            gl::DeleteShader(vsh);
            gl::DeleteShader(fsh);
        }

        Shader {
            id: program
        }
    }

    fn check_shader(shader_id: GLuint) {
        unsafe {
            let mut err = 0;
            gl::GetShaderiv(shader_id, gl::COMPILE_STATUS, &mut err);

            let mut length = 0;
            gl::GetShaderiv(shader_id, gl::INFO_LOG_LENGTH, &mut length);

            if err == 0 {
                let mut buffer = vec![0u8; length as usize];

                gl::GetShaderInfoLog(shader_id, length, &mut length, buffer.as_mut_ptr() as *mut i8);
                let log = CStr::from_ptr(buffer.as_ptr() as *const i8).to_string_lossy();
                println!("Shader compile error:\n{}", log);
            }
        }
    }
}

impl Bindable for Shader {
    fn bind(&self) {
        unsafe {
            gl::UseProgram(self.id);
        }
    }

    fn unbind(&self) {
        unsafe {
            gl::UseProgram(0);
        }
    }
}

impl Drop for Shader {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteProgram(self.id);
        }
    }
}