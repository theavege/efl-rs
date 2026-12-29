use super::*;

/// Trait for container widgets.
///
/// Provides methods for widgets that can contain other widgets.
///
/// # Parent-Child Lifecycle
///
/// When you add a child widget to a container:
/// - The child is **owned by the parent** in the EFL object tree
/// - Deleting the parent will automatically delete all its children
/// - Child widgets do **not** borrow the parent's lifetime in Rust
/// - Child handles can outlive their parent (but become invalid)
///
/// # Usage
///
/// ```no_run
/// use efltk::prelude::*;
/// use efltk::{Window, Box, Button};
///
/// let win = Window::new("app", "Title");
/// let box_ = Box::new(&win);
/// let button = Button::new(&box_);
/// // box_ owns button in the EFL tree
/// // Deleting box_ will also delete button
/// ```
pub trait ContainerExt: WidgetExt {
    fn add(&self, child: &impl WidgetExt) {
        self.set_content(child, "default");
        child.show();
    }
    fn inside(&self, func: impl Fn(&Self)) {
        func(self);
    }
}

/// Trait for box widgets.
///
/// Provides methods for creating and configuring box layout widgets.
pub trait BoxExt: ContainerExt + OrientExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_box_add(prt.as_raw()) })
            .with_homogeneous(false)
            .with_horizontal(false)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_homogeneous(self, value: bool) -> Self {
        unsafe { elm_box_homogeneous_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_padding(self, padding: i32) -> Self {
        unsafe { elm_box_padding_set(self.as_raw(), padding, padding) };
        self
    }
}

/// Trait for table widgets.
///
/// Grid layout: children occupy cells (`pack`), not a single `default` content slot.
pub trait TableExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_table_add(prt.as_raw()) })
            .with_homogeneous(false)
            .with_padding(0)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_homogeneous(self, value: bool) -> Self {
        if self.is_set() {
            unsafe { elm_table_homogeneous_set(self.as_raw(), value as Eina_Bool) };
        }
        self
    }
    fn with_padding(self, padding: i32) -> Self {
        if self.is_set() {
            unsafe { elm_table_padding_set(self.as_raw(), padding, padding) };
        }
        self
    }
    fn pack(&self, child: &impl WidgetExt, col: i32, row: i32, colspan: i32, rowspan: i32) {
        if !self.is_set() || !child.is_set() {
            return;
        }
        unsafe { elm_table_pack(self.as_raw(), child.as_raw(), col, row, colspan, rowspan) };
        child.show();
    }
    fn unpack(&self, child: &impl WidgetExt) {
        if !self.is_set() || !child.is_set() {
            return;
        }
        unsafe { elm_table_unpack(self.as_raw(), child.as_raw()) };
    }
    fn clear(&self, delete_children: bool) {
        if !self.is_set() {
            return;
        }
        unsafe { elm_table_clear(self.as_raw(), delete_children as Eina_Bool) };
    }
    fn child_at<T: WidgetExt>(&self, col: i32, row: i32) -> T {
        if !self.is_set() {
            return widget_from_efl::<T>(std::ptr::null_mut());
        }
        widget_from_efl::<T>(unsafe { elm_table_child_get(self.as_raw(), col, row) })
    }
}

/// Trait for scroller widgets.
///
/// A single-child viewport. `ContainerExt::add` sets that child.
pub trait ScrollerExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_scroller_add(prt.as_raw()) })
            .with_policy(ScrollPolicy::Auto, ScrollPolicy::Auto)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_policy(self, horizontal: ScrollPolicy, vertical: ScrollPolicy) -> Self {
        self.set_policy(horizontal, vertical);
        self
    }
    fn set_policy(&self, horizontal: ScrollPolicy, vertical: ScrollPolicy) {
        if !self.is_set() {
            return;
        }
        unsafe {
            elm_scroller_policy_set(
                self.as_raw(),
                Elm_Scroller_Policy::from(horizontal),
                Elm_Scroller_Policy::from(vertical),
            )
        };
    }
    fn with_bounce(self, horizontal: bool, vertical: bool) -> Self {
        if self.is_set() {
            unsafe {
                elm_scroller_bounce_set(
                    self.as_raw(),
                    horizontal as Eina_Bool,
                    vertical as Eina_Bool,
                )
            };
        }
        self
    }
    fn region_show(&self, x: i32, y: i32, w: i32, h: i32) {
        if !self.is_set() {
            return;
        }
        unsafe { elm_scroller_region_show(self.as_raw(), x, y, w, h) };
    }
}

/// Trait for frame widgets.
///
/// Provides methods for creating and configuring frame widgets.
pub trait FrameExt: ContainerExt {
    fn new(parent: &impl ContainerExt) -> Self {
        let prt = crate::Box::new(parent).with_horizontal(true);
        let elm = widget_from_efl::<Self>(unsafe { elm_frame_add(prt.as_raw()) })
            .with_defaults()
            .with_signal(Signal::Clicked, |wgt| wgt.call_signal(Signal::Changed));
        prt.add(&elm);
        elm
    }
    /// Returns whether the frame content is collapsed.
    ///
    /// An empty or deleted handle returns `false`.
    fn collapsed(&self) -> bool {
        if !self.is_set() {
            return false;
        }
        unsafe { elm_frame_collapse_get(self.as_raw()) != 0 }
    }
    fn set_collapsed(&self, value: bool) {
        if !self.is_set() {
            return;
        }
        unsafe { elm_frame_collapse_set(self.as_raw(), value as Eina_Bool) };
    }
    fn with_collapsed(self, value: bool) -> Self {
        self.set_collapsed(value);
        self
    }
}

/// Trait for naviframe widgets.
///
/// Provides methods for creating and configuring navigation frame widgets.
pub trait NaviframeExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_naviframe_add(prt.as_raw()) })
            .with_prev(false)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn set_prev(&self, value: bool) {
        unsafe { elm_naviframe_prev_btn_auto_pushed_set(self.as_raw(), value as Eina_Bool) };
    }
    fn with_prev(self, value: bool) -> Self {
        self.set_prev(value);
        self
    }
    fn set_content_preserve_on_pop(&self, value: bool) {
        unsafe { elm_naviframe_content_preserve_on_pop_set(self.as_raw(), value as Eina_Bool) };
    }
    fn push(&self, child: &impl WidgetExt) -> crate::WidgetItem {
        widget_item_from_efl(unsafe {
            let item = elm_naviframe_item_push(
                self.as_raw(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                child.as_raw(),
                std::ptr::null(),
            );
            elm_naviframe_item_title_visible_set(item, 0);
            item
        })
    }
}

/// Trait for panes widgets.
///
/// Provides methods for creating and configuring panes widgets.
pub trait PanesExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_panes_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_left_size(self, size: i32) -> Self {
        unsafe {
            elm_panes_content_left_min_size_set(self.as_raw(), size);
            elm_panes_content_right_size_set(self.as_raw(), 0.0);
        };
        self
    }
    fn with_right_size(self, size: i32) -> Self {
        unsafe {
            elm_panes_content_right_min_size_set(self.as_raw(), size);
            elm_panes_content_left_size_set(self.as_raw(), 0.0);
        };
        self
    }
}

/// Trait for popup widgets.
///
/// Provides methods for creating and configuring popup dialog widgets.
pub trait PopupExt: ContainerExt + Clone
where
    Self: 'static,
{
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_popup_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_cancel<F: FnMut(crate::Button) + 'static>(self, mut func: F) -> Self {
        let but = crate::Button::new(&self)
            .with_text("Cancel")
            .with_callback({
                let elm = self.clone();
                move |wgt| {
                    func(wgt);
                    elm.dismiss();
                }
            });
        self.set_content(&but, "button2");
        self
    }
    fn with_timeout(self, timeout: f64) -> Self {
        match timeout > 0.0 {
            true => self.set_timeout(timeout),
            false => self.set_close(),
        }
        self
    }
    fn with_close(self) -> Self {
        self.set_close();
        self
    }
    fn with_ok<F: FnMut(crate::Button) + 'static>(self, mut func: F) -> Self {
        let but = crate::Button::new(&self).with_text("Ok").with_callback({
            let elm = self.clone();
            move |wgt| {
                func(wgt);
                elm.dismiss();
            }
        });
        self.set_content(&but, "button1");
        self
    }
    fn warning(prt: &impl ContainerExt, message: &str) {
        Self::new(prt)
            .with_timeout(0.0)
            .set_message("dialog-info", "WARNING", message)
    }
    fn set_message(&self, icon: &str, title: &str, text: &str) {
        self.set_content(&crate::Icon::new(self).with_standard(icon), "title,icon");
        self.set_part("title,text", title);
        self.set_part("default", text);
    }
    fn set_timeout(&self, timeout: f64) {
        unsafe { elm_popup_timeout_set(self.as_raw(), timeout) };
    }
    fn set_close(&self) {
        let but = crate::Button::new(self)
            .with_text("Close")
            .with_icon("close")
            .with_callback({
                let elm = self.clone();
                move |_| elm.dismiss()
            });
        self.set_content(&but, "button3");
    }
    fn dismiss(&self) {
        unsafe { elm_popup_dismiss(self.as_raw()) };
    }
}

/// Trait for sliding panel widgets.
pub trait PanelExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_panel_add(prt.as_raw()) })
            .with_orient(PanelOrient::Left)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_orient(self, orient: PanelOrient) -> Self {
        if self.is_set() {
            unsafe { elm_panel_orient_set(self.as_raw(), Elm_Panel_Orient::from(orient)) };
        }
        self
    }
    fn set_hidden(&self, hidden: bool) {
        if self.is_set() {
            unsafe { elm_panel_hidden_set(self.as_raw(), hidden as Eina_Bool) };
        }
    }
    fn hidden(&self) -> bool {
        self.is_set() && unsafe { elm_panel_hidden_get(self.as_raw()) != 0 }
    }
    fn toggle(&self) {
        if self.is_set() {
            unsafe { elm_panel_toggle(self.as_raw()) };
        }
    }
}

/// Trait for notify (toast) widgets.
pub trait NotifyExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_notify_add(prt.as_raw()) })
            .with_timeout(3.0)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_timeout(self, timeout: f64) -> Self {
        self.set_timeout(timeout);
        self
    }
    fn set_timeout(&self, timeout: f64) {
        if self.is_set() {
            unsafe { elm_notify_timeout_set(self.as_raw(), timeout) };
        }
    }
    fn with_align(self, horizontal: Align, vertical: Align) -> Self {
        if self.is_set() {
            unsafe {
                elm_notify_align_set(self.as_raw(), f64::from(horizontal), f64::from(vertical))
            };
        }
        self
    }
}

/// Trait for photo widgets.

pub trait GridExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_grid_add(prt.as_raw()) })
            .with_grid_size(100, 100)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_grid_size(self, w: i32, h: i32) -> Self {
        if self.is_set() {
            unsafe { elm_grid_size_set(self.as_raw(), w, h) };
        }
        self
    }
    fn pack(&self, child: &impl WidgetExt, x: i32, y: i32, w: i32, h: i32) {
        if !self.is_set() || !child.is_set() {
            return;
        }
        unsafe { elm_grid_pack(self.as_raw(), child.as_raw(), x, y, w, h) };
        child.show();
    }
    fn unpack(&self, child: &impl WidgetExt) {
        if self.is_set() && child.is_set() {
            unsafe { elm_grid_unpack(self.as_raw(), child.as_raw()) };
        }
    }
    fn clear(&self, delete_children: bool) {
        if self.is_set() {
            unsafe { elm_grid_clear(self.as_raw(), delete_children as Eina_Bool) };
        }
    }
}

/// Trait for flip widgets (two faces).
pub trait FlipExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_flip_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn go(&self, mode: FlipMode) {
        if self.is_set() {
            unsafe { elm_flip_go(self.as_raw(), Elm_Flip_Mode::from(mode)) };
        }
    }
}

/// Trait for hover widgets.
pub trait HoverExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_hover_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn set_target(&self, target: &impl WidgetExt) {
        if self.is_set() && target.is_set() {
            unsafe { elm_hover_target_set(self.as_raw(), target.as_raw()) };
        }
    }
}

/// Trait for context-popup widgets.

/// Trait for bubble widgets.
pub trait BubbleExt: TextExt + ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_bubble_add(prt.as_raw()) })
            .with_pos(BubblePos::TopLeft)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_pos(self, pos: BubblePos) -> Self {
        if self.is_set() {
            unsafe { elm_bubble_pos_set(self.as_raw(), Elm_Bubble_Pos::from(pos)) };
        }
        self
    }
}

/// Trait for conformant widgets (keyboard/indicator-aware container).
pub trait ConformantExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_conformant_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
}

/// Trait for layout (Edje) widgets.
pub trait LayoutExt: TextExt + ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_layout_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn set_file(&self, file: &str, group: &str) -> bool {
        if !self.is_set() {
            return false;
        }
        let cfile = file.expect_cstring("LayoutExt::set_file");
        let cgroup = group.expect_cstring("LayoutExt::set_file group");
        let group_ptr = if group.is_empty() {
            std::ptr::null()
        } else {
            cgroup.as_ptr()
        };
        unsafe { elm_layout_file_set(self.as_raw(), cfile.as_ptr(), group_ptr) != 0 }
    }
}
