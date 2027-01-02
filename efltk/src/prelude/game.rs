use super::runtime::catch_callback_unwind;
use super::*;

/// Trait for OpenGL view widgets.
pub trait GlviewExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_glview_add(prt.as_raw()) });
        if !elm.is_set() {
            return elm;
        }
        unsafe { elm_glview_mode_set(elm.as_raw(), Elm_GLView_Mode_ELM_GLVIEW_ALPHA) };
        if !elm.is_set() {
            return elm;
        }
        unsafe { elm_object_focus_allow_set(elm.as_raw(), true as Eina_Bool) };
        if !elm.is_set() {
            return elm;
        }
        unsafe { evas_object_focus_set(elm.as_raw(), true as Eina_Bool) };
        if !elm.is_set() {
            return elm;
        }
        let elm = elm.with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_gl_size(self, w: i32, h: i32) -> Self {
        if self.is_set() {
            unsafe { elm_glview_size_set(self.as_raw(), w, h) };
        }
        self
    }
    fn gl_size(&self) -> (i32, i32) {
        let mut w = 0;
        let mut h = 0;
        if self.is_set() {
            unsafe { elm_glview_size_get(self.as_raw(), &mut w, &mut h) };
        }
        (w, h)
    }
    fn gl_api(&self) -> Option<GlApi> {
        if !self.is_set() {
            return None;
        }
        // SAFETY: EFL returns its GL API table for this GLView's active context.
        unsafe { GlApi::from_raw(elm_glview_gl_api_get(self.as_raw())) }
    }
    fn changed(&self) {
        if self.is_set() {
            unsafe { elm_glview_changed_set(self.as_raw()) };
        }
    }
    /// `love.load` — GL context is ready.
    fn with_init<F: FnMut() + 'static>(self, func: F) -> Self {
        if self.is_set() {
            glview_hooks(self.as_raw()).init = Some(Box::new(func));
        }
        self
    }
    /// `love.draw` — called with the Evas GL API and surface size.
    fn with_render<F: FnMut(&GlApi, i32, i32) + 'static>(self, func: F) -> Self {
        if self.is_set() {
            glview_hooks(self.as_raw()).render = Some(Box::new(func));
        }
        self
    }
    /// `love.keypressed` — EFL keyname (`Up`, `a`, `space`, …).
    fn with_key_down<F: FnMut(&str) + 'static>(self, func: F) -> Self {
        if self.is_set() {
            glview_hooks(self.as_raw()).key = Some(Box::new(func));
        }
        self
    }
    /// `love.mousepressed` — local x/y and button (1 = left).
    fn with_mouse_down<F: FnMut(i32, i32, i32) + 'static>(self, func: F) -> Self {
        if self.is_set() {
            glview_hooks(self.as_raw()).mouse = Some(Box::new(func));
        }
        self
    }
    /// `love.update(dt)` plus a redraw request each tick.
    fn with_tick<F: FnMut(f64) + 'static>(self, dt: f64, mut func: F) -> Self {
        if self.is_set() {
            let ptr = self.as_raw();
            crate::Timer::new(dt, move || {
                func(dt);
                if !ptr.is_null() {
                    unsafe { elm_glview_changed_set(ptr) };
                }
                true
            });
        }
        self
    }
}

const GLVIEW_HOOKS_KEY: &CStr = c"efltk.glview.hooks";

type GlInitCb = Box<dyn FnMut()>;
type GlRenderCb = Box<dyn FnMut(&GlApi, i32, i32)>;
type GlKeyCb = Box<dyn FnMut(&str)>;
type GlMouseCb = Box<dyn FnMut(i32, i32, i32)>;

struct GlviewHooks {
    init: Option<GlInitCb>,
    render: Option<GlRenderCb>,
    key: Option<GlKeyCb>,
    mouse: Option<GlMouseCb>,
    wired: bool,
    pipeline: Option<GlPipeline>,
}

struct GlPipeline {
    program: GLuint,
    vbo: GLuint,
    a_pos: i32,
    a_col: i32,
}

fn glview_hooks(obj: *mut Evas_Object) -> &'static mut GlviewHooks {
    let key = GLVIEW_HOOKS_KEY.as_ptr();
    unsafe {
        let existing = evas_object_data_get(obj, key) as *mut GlviewHooks;
        if !existing.is_null() {
            return &mut *existing;
        }
        let hooks = Box::into_raw(Box::new(GlviewHooks {
            init: None,
            render: None,
            key: None,
            mouse: None,
            wired: false,
            pipeline: None,
        }));
        evas_object_data_set(obj, key, hooks as *const c_void);
        if !(*hooks).wired {
            elm_glview_init_func_set(obj, Some(glview_init_cb));
            elm_glview_render_func_set(obj, Some(glview_render_cb));
            elm_glview_del_func_set(obj, Some(glview_gl_del_cb));
            evas_object_event_callback_add(
                obj,
                Evas_Callback_Type_EVAS_CALLBACK_KEY_DOWN,
                Some(glview_key_cb),
                std::ptr::null_mut(),
            );
            evas_object_event_callback_add(
                obj,
                Evas_Callback_Type_EVAS_CALLBACK_MOUSE_DOWN,
                Some(glview_mouse_cb),
                std::ptr::null_mut(),
            );
            evas_object_event_callback_add(
                obj,
                Evas_Callback_Type_EVAS_CALLBACK_DEL,
                Some(glview_hooks_del),
                hooks as *mut c_void,
            );
            (*hooks).wired = true;
        }
        &mut *hooks
    }
}

unsafe extern "C" fn glview_init_cb(obj: *mut Evas_Object) {
    if obj.is_null() {
        return;
    }
    let _ = catch_callback_unwind("GLView initialization callback", || {
        let pipeline = compile_gl_pipeline(unsafe { elm_glview_gl_api_get(obj) });
        let hooks = glview_hooks(obj);
        hooks.pipeline = pipeline;
        let mut init = hooks.init.take();
        if let Some(cb) = init.as_mut() {
            cb();
        }
        glview_hooks(obj).init = init;
    });
}

unsafe extern "C" fn glview_render_cb(obj: *mut Evas_Object) {
    if obj.is_null() {
        return;
    }
    let _ = catch_callback_unwind("GLView render callback", || unsafe {
        let raw = elm_glview_gl_api_get(obj);
        if raw.is_null() {
            return;
        }
        let mut w = 0;
        let mut h = 0;
        elm_glview_size_get(obj, &mut w, &mut h);
        if w <= 0 || h <= 0 {
            evas_object_geometry_get(
                obj,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut w,
                &mut h,
            );
        }
        let api = GlApi {
            api: raw,
            obj,
            w,
            h,
            batch: RefCell::new(Vec::new()),
        };
        let mut render = glview_hooks(obj).render.take();
        if let Some(cb) = render.as_mut() {
            cb(&api, w, h);
        }
        glview_hooks(obj).render = render;
        api.flush();
    });
}

unsafe extern "C" fn glview_gl_del_cb(obj: *mut Evas_Object) {
    if obj.is_null() {
        return;
    }
    let _ = catch_callback_unwind("GLView cleanup callback", || unsafe {
        let Some(pipeline) = glview_hooks(obj).pipeline.take() else {
            return;
        };
        let raw = elm_glview_gl_api_get(obj);
        if raw.is_null() {
            return;
        }
        let api = &*raw;
        if let Some(del) = api.glDeleteProgram {
            del(pipeline.program);
        }
        if let Some(del) = api.glDeleteBuffers {
            del(1, &pipeline.vbo);
        }
    });
}

unsafe extern "C" fn glview_key_cb(
    _data: *mut c_void,
    _e: *mut Evas,
    obj: *mut Evas_Object,
    event_info: *mut c_void,
) {
    if obj.is_null() || event_info.is_null() {
        return;
    }
    let _ = catch_callback_unwind("GLView key callback", || unsafe {
        let ev = event_info as *mut Evas_Event_Key_Down;
        if (*ev).keyname.is_null() {
            return;
        }
        let name = CStr::from_ptr((*ev).keyname).to_string_lossy();
        let mut key = glview_hooks(obj).key.take();
        if let Some(cb) = key.as_mut() {
            cb(&name);
        }
        glview_hooks(obj).key = key;
    });
}

unsafe extern "C" fn glview_mouse_cb(
    _data: *mut c_void,
    _e: *mut Evas,
    obj: *mut Evas_Object,
    event_info: *mut c_void,
) {
    if obj.is_null() || event_info.is_null() {
        return;
    }
    let _ = catch_callback_unwind("GLView mouse callback", || unsafe {
        let ev = event_info as *mut Evas_Event_Mouse_Down;
        let mut ox = 0;
        let mut oy = 0;
        evas_object_geometry_get(
            obj,
            &mut ox,
            &mut oy,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        let x = (*ev).canvas.x - ox;
        let y = (*ev).canvas.y - oy;
        let button = (*ev).button;
        let mut mouse = glview_hooks(obj).mouse.take();
        if let Some(cb) = mouse.as_mut() {
            cb(x, y, button);
        }
        glview_hooks(obj).mouse = mouse;
    });
}

unsafe extern "C" fn glview_hooks_del(
    data: *mut c_void,
    _e: *mut Evas,
    _obj: *mut Evas_Object,
    _event_info: *mut c_void,
) {
    if data.is_null() {
        return;
    }
    let _ = catch_callback_unwind("GLView cleanup callback", || unsafe {
        drop(Box::from_raw(data as *mut GlviewHooks));
    });
}

/// GLES helpers from `elm_glview_gl_api_get`. Safe to call only inside GL callbacks.
///
/// `fill_rect` batches into one `glDrawArrays` when the GLView shader pipeline
/// compiled; otherwise it falls back to scissored `glClear` per rectangle.
pub struct GlApi {
    api: *mut Evas_GL_API,
    obj: *mut Evas_Object,
    w: i32,
    h: i32,
    batch: RefCell<Vec<f32>>,
}

impl GlApi {
    /// Wraps EFL's GL API table.
    ///
    /// # Safety
    /// `api` must be null or point to a live EFL GL API table for the active
    /// context. The returned value must only be used while that context is
    /// current, such as during the corresponding GLView callback.
    ///
    /// # Safety
    /// `api` must be null or a valid pointer to an Evas_GL_API structure.
    pub unsafe fn from_raw(api: *mut Evas_GL_API) -> Option<Self> {
        if api.is_null() {
            None
        } else {
            Some(Self {
                api,
                obj: std::ptr::null_mut(),
                w: 0,
                h: 0,
                batch: RefCell::new(Vec::new()),
            })
        }
    }
    fn api(&self) -> &Evas_GL_API {
        unsafe { &*self.api }
    }
    pub fn clear_color(&self, r: f32, g: f32, b: f32, a: f32) {
        if let Some(func) = self.api().glClearColor {
            unsafe { func(r, g, b, a) };
        }
    }
    pub fn clear(&self) {
        if let Some(func) = self.api().glClear {
            unsafe { func(GL_COLOR_BUFFER_BIT) };
        }
    }
    pub fn viewport(&self, x: i32, y: i32, w: i32, h: i32) {
        if let Some(func) = self.api().glViewport {
            unsafe { func(x, y, w, h) };
        }
    }
    fn can_batch(&self) -> bool {
        !self.obj.is_null() && self.w > 0 && self.h > 0 && glview_hooks(self.obj).pipeline.is_some()
    }
    /// Fill a top-left-origin rectangle. Batched when a GLES2 pipeline exists.
    pub fn fill_rect(&self, x: i32, y: i32, w: i32, h: i32, view_h: i32, rgb: [f32; 3]) {
        if w <= 0 || h <= 0 {
            return;
        }
        if self.can_batch() {
            let x0 = x as f32;
            let y0 = y as f32;
            let x1 = (x + w) as f32;
            let y1 = (y + h) as f32;
            let mut batch = self.batch.borrow_mut();
            for (px, py) in [(x0, y0), (x1, y0), (x0, y1), (x1, y0), (x1, y1), (x0, y1)] {
                batch.push((px / self.w as f32) * 2.0 - 1.0);
                batch.push(1.0 - (py / self.h as f32) * 2.0);
                batch.extend_from_slice(&rgb);
            }
            return;
        }
        self.fill_rect_scissor(x, y, w, h, view_h, rgb);
    }
    fn fill_rect_scissor(&self, x: i32, y: i32, w: i32, h: i32, view_h: i32, rgb: [f32; 3]) {
        let gy = view_h - y - h;
        let api = self.api();
        if let Some(enable) = api.glEnable {
            unsafe { enable(GL_SCISSOR_TEST) };
        }
        if let Some(scissor) = api.glScissor {
            unsafe { scissor(x, gy, w, h) };
        }
        self.clear_color(rgb[0], rgb[1], rgb[2], 1.0);
        self.clear();
        if let Some(disable) = api.glDisable {
            unsafe { disable(GL_SCISSOR_TEST) };
        }
    }
    fn flush(&self) {
        let verts = self.batch.take();
        if verts.is_empty() || self.obj.is_null() {
            return;
        }
        let Some(pipeline) = glview_hooks(self.obj).pipeline.as_ref() else {
            return;
        };
        let api = self.api();
        let Some(use_program) = api.glUseProgram else {
            return;
        };
        let Some(bind) = api.glBindBuffer else {
            return;
        };
        let Some(buffer_data) = api.glBufferData else {
            return;
        };
        let Some(attrib) = api.glVertexAttribPointer else {
            return;
        };
        let Some(enable_attr) = api.glEnableVertexAttribArray else {
            return;
        };
        let Some(draw) = api.glDrawArrays else {
            return;
        };
        let stride = (5 * std::mem::size_of::<f32>()) as GLsizei;
        let count = (verts.len() / 5) as GLsizei;
        unsafe {
            if let Some(disable) = api.glDisable {
                disable(GL_SCISSOR_TEST);
            }
            use_program(pipeline.program);
            bind(GL_ARRAY_BUFFER, pipeline.vbo);
            buffer_data(
                GL_ARRAY_BUFFER,
                (verts.len() * std::mem::size_of::<f32>()) as GLsizeiptr,
                verts.as_ptr() as *const c_void,
                GL_DYNAMIC_DRAW,
            );
            attrib(
                pipeline.a_pos as GLuint,
                2,
                GL_FLOAT,
                GL_FALSE as GLboolean,
                stride,
                std::ptr::null(),
            );
            enable_attr(pipeline.a_pos as GLuint);
            attrib(
                pipeline.a_col as GLuint,
                3,
                GL_FLOAT,
                GL_FALSE as GLboolean,
                stride,
                (2 * std::mem::size_of::<f32>()) as *const c_void,
            );
            enable_attr(pipeline.a_col as GLuint);
            draw(GL_TRIANGLES, 0, count);
            use_program(0);
            bind(GL_ARRAY_BUFFER, 0);
        }
    }
}

fn compile_shader(api: &Evas_GL_API, kind: GLenum, src: &CStr) -> Option<GLuint> {
    let create = api.glCreateShader?;
    let source = api.glShaderSource?;
    let compile = api.glCompileShader?;
    let getiv = api.glGetShaderiv?;
    let sh = unsafe { create(kind) };
    if sh == 0 {
        return None;
    }
    let ptr = src.as_ptr();
    unsafe {
        source(sh, 1, &ptr, std::ptr::null());
        compile(sh);
        let mut ok = 0;
        getiv(sh, GL_COMPILE_STATUS, &mut ok);
        if ok == 0 {
            if let Some(del) = api.glDeleteShader {
                del(sh);
            }
            return None;
        }
    }
    Some(sh)
}

fn compile_gl_pipeline(raw: *mut Evas_GL_API) -> Option<GlPipeline> {
    if raw.is_null() {
        return None;
    }
    let api = unsafe { &*raw };
    let vs = compile_shader(
        api,
        GL_VERTEX_SHADER,
        c"attribute vec2 a_pos; attribute vec3 a_col; varying vec3 v_col; void main(){ gl_Position = vec4(a_pos, 0.0, 1.0); v_col = a_col; }",
    )?;
    let fs = compile_shader(
        api,
        GL_FRAGMENT_SHADER,
        c"precision mediump float; varying vec3 v_col; void main(){ gl_FragColor = vec4(v_col, 1.0); }",
    )?;
    let create_prog = api.glCreateProgram?;
    let attach = api.glAttachShader?;
    let bind_attr = api.glBindAttribLocation?;
    let link = api.glLinkProgram?;
    let getiv = api.glGetProgramiv?;
    let gen_buffers = api.glGenBuffers?;
    let prog = unsafe { create_prog() };
    if prog == 0 {
        return None;
    }
    unsafe {
        attach(prog, vs);
        attach(prog, fs);
        bind_attr(prog, 0, c"a_pos".as_ptr());
        bind_attr(prog, 1, c"a_col".as_ptr());
        link(prog);
        let mut ok = 0;
        getiv(prog, GL_LINK_STATUS, &mut ok);
        if let Some(del) = api.glDeleteShader {
            del(vs);
            del(fs);
        }
        if ok == 0 {
            if let Some(del) = api.glDeleteProgram {
                del(prog);
            }
            return None;
        }
        let mut vbo = 0;
        gen_buffers(1, &mut vbo);
        if vbo == 0 {
            if let Some(del) = api.glDeleteProgram {
                del(prog);
            }
            return None;
        }
        Some(GlPipeline {
            program: prog,
            vbo,
            a_pos: 0,
            a_col: 1,
        })
    }
}

/// LÖVE-shaped game callbacks. The EFL host below is `love.run`.
pub trait Game: Default + 'static {
    fn load(&mut self) {}
    fn update(&mut self, dt: f64);
    fn draw(&self, gl: &GlApi, w: i32, h: i32);
    fn keypressed(&mut self, key: &str);
    fn mount(prt: &impl ContainerExt) -> crate::Timer {
        let world = Rc::new(RefCell::new(Self::default()));
        world.borrow_mut().load();
        let view = crate::Glview::new(prt)
            .with_key_down({
                let world = world.clone();
                move |key| world.borrow_mut().keypressed(key)
            })
            .with_render({
                let world = world.clone();
                move |gl, w, h| world.borrow().draw(gl, w, h)
            });
        crate::Timer::new(1.0 / 60.0, move || {
            if !view.is_set() {
                return false;
            }
            world.borrow_mut().update(1.0 / 60.0);
            unsafe { elm_glview_changed_set(view.as_raw()) };
            true
        })
    }
    fn run(title: &str, width: i32, height: i32) -> EflResult<()> {
        run_with_guard(|| {
            let win = crate::Window::new("Main", title)
                .with_min_size(width, height)
                .with_center(true);
            let timer = Self::mount(&win);
            (win, timer)
        })
    }
}
