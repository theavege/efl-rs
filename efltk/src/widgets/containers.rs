use super::*;

impl_widget!(Frame);

impl ContainerExt for Frame {}
impl TextExt for Frame {}
impl InputExt<bool> for Frame {
    fn value(&self) -> bool {
        unsafe { elm_frame_collapse_get(self.as_raw()) != 0 }
    }
    fn set_value(&self, value: bool) {
        unsafe { elm_frame_collapse_set(self.as_raw(), value as Eina_Bool) };
    }
}
impl FrameExt for Frame {}

pub struct Naviframe {
    pub(crate) obj: Option<NonNull<Evas_Object>>,
    pub(crate) lst: Rc<RefCell<Vec<WidgetItem>>>,
    alive: Rc<Cell<bool>>,
}

impl Default for Naviframe {
    fn default() -> Self {
        Self {
            obj: None,
            lst: Rc::default(),
            alive: Rc::new(Cell::new(false)),
        }
    }
}

impl Naviframe {
    pub fn set_top(&self, value: usize) {
        if self.lst.borrow().len() > value {
            self.to_top(&self.lst.borrow()[value]);
        };
    }
    pub fn promote(&self) {
        if !self.is_set() {
            return;
        }
        self.to_top(&self.bottom())
    }
    fn bottom(&self) -> WidgetItem {
        widget_item_from_efl(unsafe { elm_naviframe_bottom_item_get(self.as_raw()) })
    }
    fn to_top(&self, item: &WidgetItem) {
        if !item.is_set() {
            return;
        }
        unsafe { elm_naviframe_item_promote(item.as_raw()) };
    }
}

unsafe impl WidgetExt for Naviframe {
    fn as_raw(&self) -> *mut Evas_Object {
        assert!(self.is_set(), "Empty Naviframe!");
        self.obj.expect("Empty Evas_Object!").as_ptr()
    }
    unsafe fn from_raw(obj: *mut Evas_Object) -> Self {
        Self {
            obj: NonNull::new(obj),
            lst: Rc::default(),
            alive: prelude::widget_liveness(obj).unwrap_or_else(|| Rc::new(Cell::new(false))),
        }
    }
    fn is_set(&self) -> bool {
        self.obj.is_some() && self.alive.get()
    }
}
impl ContainerExt for Naviframe {
    fn add(&self, child: &impl WidgetExt) {
        self.lst.borrow_mut().push(self.push(child));
        child.show();
    }
}
impl NaviframeExt for Naviframe {}

impl_widget!(Panes);

impl ContainerExt for Panes {
    fn add(&self, child: &impl WidgetExt) {
        match self.content("left") {
            None => self.set_content(child, "left"),
            _ => self.set_content(child, "right"),
        }
        child.show();
    }
}
impl OrientExt for Panes {
    fn with_horizontal(self, value: bool) -> Self {
        unsafe { elm_panes_horizontal_set(self.as_raw(), value as Eina_Bool) };
        self.set_weight(value, !value);
        self
    }
}
impl PanesExt for Panes {}

#[derive(Clone)]
pub struct Popup(
    Option<NonNull<Evas_Object>>,
    PhantomData<*const ()>,
    Rc<Cell<bool>>,
);

impl Default for Popup {
    fn default() -> Self {
        Self(None, PhantomData, Rc::new(Cell::new(false)))
    }
}

unsafe impl WidgetExt for Popup {
    fn as_raw(&self) -> *mut Evas_Object {
        assert!(self.is_set(), "Empty Evas_Object!");
        self.0.expect("Empty Evas_Object!").as_ptr()
    }
    unsafe fn from_raw(obj: *mut Evas_Object) -> Self {
        Self(
            NonNull::new(obj),
            PhantomData,
            prelude::widget_liveness(obj).unwrap_or_else(|| Rc::new(Cell::new(false))),
        )
    }
    fn is_set(&self) -> bool {
        self.0.is_some() && self.2.get()
    }
}
impl PopupExt for Popup {}
impl ContainerExt for Popup {}

impl_widget!(Window);

impl ContainerExt for Window {
    fn add(&self, child: &impl WidgetExt) {
        unsafe { elm_win_resize_object_add(self.as_raw(), child.as_raw()) };
        child.show();
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        if self.is_set() {
            self.del();
        }
    }
}
impl WindowExt for Window {}

impl_widget!(Box);
impl ContainerExt for Box {
    fn add(&self, child: &impl WidgetExt) {
        unsafe {
            elm_box_pack_end(self.as_raw(), child.as_raw());
            elm_box_recalculate(self.as_raw());
        };
        child.show();
    }
}
impl OrientExt for Box {
    fn with_horizontal(self, value: bool) -> Self {
        unsafe { elm_box_horizontal_set(self.as_raw(), value as Eina_Bool) };
        self.set_weight(value, !value);
        self
    }
}
impl BoxExt for Box {}

impl_widget!(Table);
impl ContainerExt for Table {
    fn add(&self, child: &impl WidgetExt) {
        self.pack(child, 0, 0, 1, 1);
    }
}
impl TableExt for Table {}

impl_widget!(Scroller);
impl ContainerExt for Scroller {}
impl ScrollerExt for Scroller {}

impl_widget!(Panel);
impl ContainerExt for Panel {}
impl PanelExt for Panel {}

impl_widget!(Notify);
impl ContainerExt for Notify {}
impl NotifyExt for Notify {}

impl_widget!(Grid);
impl ContainerExt for Grid {
    fn add(&self, child: &impl WidgetExt) {
        self.pack(child, 0, 0, 100, 100);
    }
}
impl GridExt for Grid {}

impl_widget!(Flip);
impl ContainerExt for Flip {
    fn add(&self, child: &impl WidgetExt) {
        match self.content("front") {
            None => self.set_content(child, "front"),
            _ => self.set_content(child, "back"),
        }
        child.show();
    }
}
impl FlipExt for Flip {}

impl_widget!(Hover);
impl ContainerExt for Hover {}
impl HoverExt for Hover {}

impl_widget!(Bubble);
impl TextExt for Bubble {}
impl ContainerExt for Bubble {}
impl BubbleExt for Bubble {}

impl_widget!(Conformant);
impl ContainerExt for Conformant {}
impl ConformantExt for Conformant {}

impl_widget!(Layout);
impl TextExt for Layout {}
impl ContainerExt for Layout {}
impl LayoutExt for Layout {}
