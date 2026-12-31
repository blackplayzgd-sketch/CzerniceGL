use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::rc::Rc;
use gl::types::{GLfloat, GLint, GLuint};
use crate::Bindable;

pub struct Shader {
    pub id: u32,
    pub name: &'static str,
    pub vtx: String,
    pub fsh: String,
}

pub type ShaderRef = Rc<RefCell<Shader>>;

thread_local! {
    pub static SHADERS: RefCell<Vec<ShaderRef>> =
        RefCell::new(Vec::new());
}

impl Shader {
    pub fn new(name: &'static str, vertex_source: &str, fragment_source: &str) -> ShaderRef {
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

        let shader = Rc::new(RefCell::new(Shader {
            id: program,
            name,
            vtx: vertex_source.to_string(),
            fsh: fragment_source.to_string(),
        }));

        SHADERS.with(|shaders| {
            shaders.borrow_mut().push(shader.clone())
        });

        shader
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

    fn get_program_log(program_id: GLuint) {
        unsafe {
            let mut err = 0;
            gl::GetProgramiv(program_id, gl::LINK_STATUS, &mut err);

            let mut length = 0;
            gl::GetProgramiv(program_id, gl::INFO_LOG_LENGTH, &mut length);

            if err == 0 {
                let mut buffer = vec![0u8; length as usize];

                gl::GetProgramInfoLog(program_id, length, &mut length, buffer.as_mut_ptr() as *mut i8);
                let log = CStr::from_ptr(buffer.as_ptr() as *const i8).to_string_lossy();
                println!("Shader compile error:\n{}", log);
            }
        }
    }

    pub fn recreate(&mut self) {
        unsafe {
            let vsh = gl::CreateShader(gl::VERTEX_SHADER);
            let fsh = gl::CreateShader(gl::FRAGMENT_SHADER);

            let vss = CString::new(self.vtx.clone())
                .map_err(|e| e.to_string()).unwrap();

            let fss = CString::new(self.fsh.clone())
                .map_err(|e| e.to_string()).unwrap();

            gl::ShaderSource(vsh, 1, &vss.as_ptr(), std::ptr::null());
            gl::ShaderSource(fsh, 1, &fss.as_ptr(), std::ptr::null());

            gl::CompileShader(vsh);
            gl::CompileShader(fsh);

            Self::check_shader(vsh);
            Self::check_shader(fsh);

            let program = gl::CreateProgram();

            gl::AttachShader(program, vsh);
            gl::AttachShader(program, fsh);

            gl::LinkProgram(program);

            let mut success = 0;
            gl::GetProgramiv(
                program,
                gl::LINK_STATUS,
                &mut success,
            );

            gl::DetachShader(program, vsh);
            gl::DetachShader(program, fsh);

            gl::DeleteShader(vsh);
            gl::DeleteShader(fsh);

            if success == 0 {
                Self::get_program_log(program);
            }

            gl::DeleteProgram(self.id);
            self.id = program;
        }
    }

    fn loc(&self, name: &str) -> GLint {
        unsafe {
            gl::GetUniformLocation(self.id, CString::new(name).unwrap().as_ptr())
        }
    }

    pub fn uniform1i(&self, name: &str, value: GLint) {
        unsafe {
            gl::Uniform1i(self.loc(name), value);
        }
    }

    pub fn uniform1f(&self, name: &str, value: GLfloat) {
        unsafe {
            gl::Uniform1f(self.loc(name), value);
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