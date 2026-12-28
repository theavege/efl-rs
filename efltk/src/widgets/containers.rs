use super::*;
use std::ffi::CStr;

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

impl_widget!(Naviframe);

const NAVIFRAME_ITEMS: &CStr = c"efltk.naviframe.items";

fn naviframe_items(obj: *mut Evas_Object) -> *mut Vec<WidgetItem> {
    let key = NAVIFRAME_ITEMS.as_ptr();
    unsafe {
        let existing = evas_object_data_get(obj, key) as *mut Vec<WidgetItem>;
        if !existing.is_null() {
            return existing;
        }
        let items = Box::into_raw(Box::new(Vec::new()));
        evas_object_data_set(obj, key, items as *const c_void);
        evas_object_event_callback_add(
            obj,
            Evas_Callback_Type_EVAS_CALLBACK_DEL,
            Some(free_naviframe_items),
            items as *mut c_void,
        );
        items
    }
}

unsafe extern "C" fn free_naviframe_items(
    data: *mut c_void,
    _evas: *mut Evas,
    _object: *mut Evas_Object,
    _event_info: *mut c_void,
) {
    if !data.is_null() {
        drop(unsafe { Box::from_raw(data as *mut Vec<WidgetItem>) });
    }
}

impl Naviframe {
    fn with_items<R>(&self, f: impl FnOnce(&mut Vec<WidgetItem>) -> R) -> R {
        let items = naviframe_items(self.as_raw());
        f(unsafe { &mut *items })
    }
    pub fn set_top(&self, value: usize) {
        if !self.is_set() {
            return;
        }
        let item = self.with_items(|items| items.get(value).copied());
        if let Some(item) = item {
            self.to_top(&item);
        }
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
        unsafe { elm_naviframe_item_promote(item.as_ffi()) };
    }
}

impl ContainerExt for Naviframe {
    fn add(&self, child: &impl WidgetExt) {
        let item = self.push(child);
        self.with_items(|items| items.push(item));
        child.show();
    }
}
impl NaviframeExt for Naviframe {}

impl_widget!(Panes);

impl ContainerExt for Panes {
    fn add(&self, child: &impl WidgetExt) {
        if self.content("left") {
            self.set_content(child, "right");
        } else {
            self.set_content(child, "left");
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
pub struct Popup(Option<NonNull<Evas_Object>>, PhantomData<*const ()>);

impl Default for Popup {
    fn default() -> Self {
        Self(None, PhantomData)
    }
}

unsafe impl WidgetExt for Popup {
    fn as_raw(&self) -> *mut Evas_Object {
        assert!(self.is_set(), "Empty Evas_Object!");
        self.0.expect("Empty Evas_Object!").as_ptr()
    }
    unsafe fn from_raw(obj: *mut Evas_Object) -> Self {
        track_widget(obj);
        Self(NonNull::new(obj), PhantomData)
    }
    fn is_set(&self) -> bool {
        self.0
            .map(|ptr| widget_is_live(ptr.as_ptr()))
            .unwrap_or(false)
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
        if self.content("front") {
            self.set_content(child, "back");
        } else {
            self.set_content(child, "front");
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
