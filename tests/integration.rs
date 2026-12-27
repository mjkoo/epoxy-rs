// Exercises the crate the way its dependents do: functions are loaded with
// `epoxy::load`, or with `epoxy::load_with` on a libepoxy opened by name with
// libloading. GL is then driven both directly through epoxy and through glow
// fed by `epoxy::get_proc_addr`.
//
// A headless context stands in for the GtkGLArea dependents draw into: epoxy
// only needs some context to be current. It uses EGL on Mesa's surfaceless
// platform and runs every check once for desktop GL and once for GLES.

#![cfg(target_os = "linux")]

extern crate epoxy;
extern crate glow;
extern crate libloading;

use glow::HasContext;
use std::ffi::CStr;
use std::os::raw::c_void;
use std::ptr;

const SIZE: i32 = 4;

const LIBEPOXY: &str = "libepoxy.so.0";

mod context {
    use libloading::Library;
    use std::os::raw::{c_char, c_int, c_uint, c_void};
    use std::ptr;

    const EGL_PLATFORM_SURFACELESS_MESA: c_uint = 0x31DD;
    const EGL_SURFACE_TYPE: c_int = 0x3033;
    const EGL_PBUFFER_BIT: c_int = 0x0001;
    const EGL_RENDERABLE_TYPE: c_int = 0x3040;
    const EGL_OPENGL_BIT: c_int = 0x0008;
    const EGL_OPENGL_ES3_BIT: c_int = 0x0040;
    const EGL_NONE: c_int = 0x3038;
    const EGL_OPENGL_API: c_uint = 0x30A2;
    const EGL_OPENGL_ES_API: c_uint = 0x30A0;
    const EGL_CONTEXT_MAJOR_VERSION: c_int = 0x3098;
    const EGL_CONTEXT_MINOR_VERSION: c_int = 0x30FB;

    pub fn apis() -> Vec<&'static str> {
        vec!["gl", "gles"]
    }

    pub fn make_current(api: &str) {
        let gles = api == "gles";
        unsafe {
            // Leaked so the context outlives this function.
            let egl: &'static Library =
                Box::leak(Box::new(Library::new("libEGL.so.1").expect("libEGL.so.1")));
            let get_proc: libloading::Symbol<unsafe extern "C" fn(*const c_char) -> *const c_void> =
                egl.get(b"eglGetProcAddress").unwrap();
            let get_platform_display: unsafe extern "C" fn(c_uint, *mut c_void, *const isize) -> *mut c_void =
                std::mem::transmute(get_proc(b"eglGetPlatformDisplayEXT\0".as_ptr() as *const c_char));
            let initialize: libloading::Symbol<unsafe extern "C" fn(*mut c_void, *mut c_int, *mut c_int) -> c_uint> =
                egl.get(b"eglInitialize").unwrap();
            let choose_config: libloading::Symbol<
                unsafe extern "C" fn(*mut c_void, *const c_int, *mut *mut c_void, c_int, *mut c_int) -> c_uint,
            > = egl.get(b"eglChooseConfig").unwrap();
            let bind_api: libloading::Symbol<unsafe extern "C" fn(c_uint) -> c_uint> =
                egl.get(b"eglBindAPI").unwrap();
            let create_context: libloading::Symbol<
                unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *const c_int) -> *mut c_void,
            > = egl.get(b"eglCreateContext").unwrap();
            let make_current: libloading::Symbol<
                unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void) -> c_uint,
            > = egl.get(b"eglMakeCurrent").unwrap();

            let dpy = get_platform_display(EGL_PLATFORM_SURFACELESS_MESA, ptr::null_mut(), ptr::null());
            assert!(!dpy.is_null(), "no surfaceless EGL display");
            assert_eq!(initialize(dpy, ptr::null_mut(), ptr::null_mut()), 1);

            let renderable = if gles { EGL_OPENGL_ES3_BIT } else { EGL_OPENGL_BIT };
            let attribs = [EGL_SURFACE_TYPE, EGL_PBUFFER_BIT, EGL_RENDERABLE_TYPE, renderable, EGL_NONE];
            let (mut config, mut nconfig) = (ptr::null_mut(), 0);
            assert_eq!(choose_config(dpy, attribs.as_ptr(), &mut config, 1, &mut nconfig), 1);
            assert!(nconfig > 0, "no EGL config for {}", api);

            assert_eq!(bind_api(if gles { EGL_OPENGL_ES_API } else { EGL_OPENGL_API }), 1);
            let version = if gles { [3, 2] } else { [4, 5] };
            let ctx_attribs = [
                EGL_CONTEXT_MAJOR_VERSION, version[0],
                EGL_CONTEXT_MINOR_VERSION, version[1],
                EGL_NONE,
            ];
            let ctx = create_context(dpy, config, ptr::null_mut(), ctx_attribs.as_ptr());
            assert!(!ctx.is_null(), "eglCreateContext failed for {}", api);
            assert_eq!(make_current(dpy, ptr::null_mut(), ptr::null_mut(), ctx), 1);
        }
    }
}

fn load_with_libloading() {
    // Leaked so the dispatch table stays mapped for the rest of the process.
    let lib: &'static libloading::Library = Box::leak(Box::new(
        unsafe { libloading::Library::new(LIBEPOXY) }.expect(LIBEPOXY),
    ));
    epoxy::load_with(|name| unsafe {
        lib.get::<*const c_void>(name.as_bytes())
            .map(|sym| *sym)
            .unwrap_or(ptr::null())
    });
}

fn render_direct(rgba: [f32; 4]) -> [u8; 4] {
    unsafe {
        let (mut fbo, mut rb) = (0, 0);
        epoxy::GenFramebuffers(1, &mut fbo);
        epoxy::BindFramebuffer(epoxy::FRAMEBUFFER, fbo);
        epoxy::GenRenderbuffers(1, &mut rb);
        epoxy::BindRenderbuffer(epoxy::RENDERBUFFER, rb);
        epoxy::RenderbufferStorage(epoxy::RENDERBUFFER, epoxy::RGBA8, SIZE, SIZE);
        epoxy::FramebufferRenderbuffer(epoxy::FRAMEBUFFER, epoxy::COLOR_ATTACHMENT0, epoxy::RENDERBUFFER, rb);
        assert_eq!(epoxy::CheckFramebufferStatus(epoxy::FRAMEBUFFER), epoxy::FRAMEBUFFER_COMPLETE);

        epoxy::ClearColor(rgba[0], rgba[1], rgba[2], rgba[3]);
        epoxy::Clear(epoxy::COLOR_BUFFER_BIT);
        let mut px = [0u8; 4];
        epoxy::ReadPixels(0, 0, 1, 1, epoxy::RGBA, epoxy::UNSIGNED_BYTE, px.as_mut_ptr() as *mut c_void);
        assert_eq!(epoxy::GetError(), epoxy::NO_ERROR);

        epoxy::BindFramebuffer(epoxy::FRAMEBUFFER, 0);
        epoxy::DeleteRenderbuffers(1, &rb);
        epoxy::DeleteFramebuffers(1, &fbo);
        px
    }
}

fn render_glow(gl: &glow::Context, rgba: [f32; 4]) -> [u8; 4] {
    unsafe {
        let fbo = gl.create_framebuffer().unwrap();
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        let rb = gl.create_renderbuffer().unwrap();
        gl.bind_renderbuffer(glow::RENDERBUFFER, Some(rb));
        gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, SIZE, SIZE);
        gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(rb));
        assert_eq!(gl.check_framebuffer_status(glow::FRAMEBUFFER), glow::FRAMEBUFFER_COMPLETE);

        gl.clear_color(rgba[0], rgba[1], rgba[2], rgba[3]);
        gl.clear(glow::COLOR_BUFFER_BIT);
        let mut px = [0u8; 4];
        gl.read_pixels(0, 0, 1, 1, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut px)));
        assert_eq!(gl.get_error(), glow::NO_ERROR);

        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        gl.delete_renderbuffer(rb);
        gl.delete_framebuffer(fbo);
        px
    }
}

/// Loads epoxy like dependents do and renders through it directly and via glow.
#[test]
fn loads_and_renders_like_dependents() {
    // One test function: `load_with` writes process-global storage, so
    // parallel test threads would race on it.
    // `epoxy::load` goes first, before anything else has opened libepoxy.
    let loaders: [(&str, fn()); 2] = [("load", epoxy::load), ("load_with", load_with_libloading)];
    for (loader, load) in loaders {
        for api in context::apis() {
            context::make_current(api);
            epoxy::load_with(|_| ptr::null());
            assert!(!epoxy::Clear::is_loaded());
            load();

            assert!(epoxy::GetString::is_loaded());
            assert!(epoxy::Clear::is_loaded());
            let version = unsafe { CStr::from_ptr(epoxy::GetString(epoxy::VERSION) as *const _) };
            let version = version.to_str().unwrap();
            assert!(!version.is_empty());
            assert_eq!(version.starts_with("OpenGL ES"), api == "gles", "{} {}: {}", loader, api, version);

            assert_eq!(render_direct([1.0, 0.0, 0.0, 1.0]), [255, 0, 0, 255], "{} {} direct", loader, api);

            assert!(!epoxy::get_proc_addr("glClear").is_null());
            assert!(epoxy::get_proc_addr("glNotARealFunction").is_null());
            let gl = unsafe { glow::Context::from_loader_function(epoxy::get_proc_addr) };
            assert_eq!(
                unsafe { gl.get_parameter_string(glow::VERSION) },
                version,
                "{} {} glow sees a different context",
                loader,
                api
            );
            assert_eq!(render_glow(&gl, [0.0, 0.0, 1.0, 1.0]), [0, 0, 255, 255], "{} {} glow", loader, api);
        }
    }
}
