use super::*;

/// Trait for menu widgets.
///
/// Provides methods for creating and configuring popup menu widgets.
pub trait MenuExt: SelectorExt {
    fn popup(prt: &impl WidgetExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_menu_add(prt.window().as_raw()) })
            .with_defaults()
            .with_signal(Signal::Selected, |wgt| wgt.call_signal(Signal::Changed));
        elm.close();
        elm
    }
    fn with_appends<F: FnMut(Self) + 'static + Clone>(self, items: &[&str], func: F) -> Self {
        for item in items {
            self.append(item, item, func.clone());
        }
        self
    }
    fn append<F: FnMut(Self) + 'static>(
        &self,
        icon: &str,
        label: &str,
        func: F,
    ) -> crate::WidgetItem {
        let raw_ptr = box_callback(func);
        let c_icon = icon.expect_cstring("MenuExt::append icon");
        let c_label = label.expect_cstring("MenuExt::append label");
        let item = widget_item_from_efl(unsafe {
            elm_menu_item_add(
                self.as_raw(),
                std::ptr::null_mut(),
                c_icon.as_ptr(),
                c_label.as_ptr(),
                Some(smart_cb::<Self>),
                raw_ptr as *mut c_void,
            )
        });
        attach_item_del_cb::<Self>(
            if item.is_set() {
                item.as_raw()
            } else {
                std::ptr::null_mut()
            },
            raw_ptr,
        );
        item
    }
    fn close(&self) {
        unsafe { elm_menu_close(self.as_raw()) }
    }
    fn open(&self, x: i32, y: i32) {
        unsafe {
            elm_menu_open(self.as_raw());
            elm_menu_move(self.as_raw(), x, y);
        }
    }
}

/// Trait for selector widgets (List, SegmentControl, Menu, Radio).
///
/// Provides methods for widgets that allow selection from multiple items.
pub trait SelectorExt: InputExt<i32> {
    fn add(&self, label: &str) -> crate::WidgetItem {
        self.try_add(label).unwrap_or_else(|err| panic!("{err}"))
    }
    /// Adds an item to the selector, returning an error for invalid strings or an empty widget.
    fn try_add(&self, label: &str) -> EflResult<crate::WidgetItem> {
        let _ = label;
        Err(EflError::Other(
            "try_add is not implemented for this selector".into(),
        ))
    }
    fn length(&self) -> u32;
    fn clear(&self);
    fn add_items(&self, items: &[&str]) {
        for item in items {
            self.add(item);
        }
    }
    /// Adds multiple items to the selector, returning an error on failure.
    fn try_add_items(&self, items: &[&str]) -> EflResult<()> {
        for item in items {
            self.try_add(item)?;
        }
        Ok(())
    }
    fn with_items(self, items: &[&str]) -> Self {
        self.add_items(items);
        self
    }
    /// Sets items and returns the widget, or an error on failure.
    fn try_with_items(self, items: &[&str]) -> EflResult<Self> {
        self.try_add_items(items)?;
        Ok(self)
    }
}
/// Trait for slider widgets.
///
/// Provides methods for creating and configuring slider widgets.

/// Trait for list widgets.
///
/// Provides methods for creating and configuring list widgets.
pub trait ListExt: SelectorExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe {
            let ptr = elm_list_add(prt.as_raw());
            elm_list_mode_set(ptr, Elm_List_Mode_ELM_LIST_SCROLL);
            elm_list_scroller_policy_set(
                ptr,
                Elm_Scroller_Policy_ELM_SCROLLER_POLICY_AUTO,
                Elm_Scroller_Policy_ELM_SCROLLER_POLICY_AUTO,
            );
            elm_list_go(ptr);
            ptr
        })
        .with_defaults()
        .with_signal(Signal::Selected, |wgt| wgt.call_signal(Signal::Changed));
        prt.add(&elm);
        elm
    }
    fn add_item<F: FnMut(Self) + 'static>(
        &self,
        icon_: &str,
        label_: &str,
        func: F,
    ) -> crate::WidgetItem {
        let raw_ptr = box_callback(func);
        let c_icon = icon_.expect_cstring("ListExt::add_item");
        let item = widget_item_from_efl(unsafe {
            elm_list_item_append(
                self.as_raw(),
                c_icon.as_ptr(),
                crate::Icon::new(self).with_standard(label_).as_raw(),
                std::ptr::null_mut(),
                Some(smart_cb::<Self>),
                raw_ptr as *mut c_void,
            )
        });
        attach_item_del_cb::<Self>(
            if item.is_set() {
                item.as_raw()
            } else {
                std::ptr::null_mut()
            },
            raw_ptr,
        );
        item
    }
}

/// Trait for diskselector widgets.
pub trait DiskselectorExt: SelectorExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_diskselector_add(prt.as_raw()) })
            .with_defaults()
            .with_signal(Signal::Selected, |wgt| wgt.call_signal(Signal::Changed));
        prt.add(&elm);
        elm
    }
}

/// Trait for toolbar widgets.
pub trait ToolbarExt: SelectorExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_toolbar_add(prt.as_raw()) })
            .with_defaults()
            .with_signal(Signal::Selected, |wgt| wgt.call_signal(Signal::Changed));
        prt.add(&elm);
        elm
    }
}

/// Trait for genlist widgets (virtualized list, label items).
pub trait GenlistExt: SelectorExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_genlist_add(prt.as_raw()) })
            .with_defaults()
            .with_signal(Signal::Selected, |wgt| wgt.call_signal(Signal::Changed));
        prt.add(&elm);
        elm
    }
}

/// Trait for virtual-coordinate grid widgets.

/// Trait for gengrid widgets (virtualized grid, label items).
pub trait GengridExt: SelectorExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_gengrid_add(prt.as_raw()) })
            .with_defaults()
            .with_signal(Signal::Selected, |wgt| wgt.call_signal(Signal::Changed));
        prt.add(&elm);
        elm
    }
}

/// Trait for slideshow widgets (image-file items).

/// Trait for multibuttonentry widgets.
pub trait MultibuttonentryExt: SelectorExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_multibuttonentry_add(prt.as_raw()) })
            .with_defaults();
        prt.add(&elm);
        elm
    }
}

/// Trait for combobox widgets.
pub trait ComboboxExt: SelectorExt + TextExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_combobox_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn hover_begin(&self) {
        if self.is_set() {
            unsafe { elm_combobox_hover_begin(self.as_raw()) };
        }
    }
    fn hover_end(&self) {
        if self.is_set() {
            unsafe { elm_combobox_hover_end(self.as_raw()) };
        }
    }
    fn expanded(&self) -> bool {
        self.is_set() && unsafe { elm_combobox_expanded_get(self.as_raw()) != 0 }
    }
}
