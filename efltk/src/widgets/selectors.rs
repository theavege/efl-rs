use super::*;

fn item_index(
    selected: *mut Evas_Object,
    mut cursor: *mut Evas_Object,
    mut next: impl FnMut(*mut Evas_Object) -> *mut Evas_Object,
) -> i32 {
    if selected.is_null() {
        return -1;
    }
    let mut count = 0;
    while !cursor.is_null() && cursor != selected {
        count += 1;
        cursor = next(cursor);
    }
    if cursor.is_null() { -1 } else { count }
}

fn select_nth(
    value: i32,
    length: u32,
    cursor: impl FnOnce() -> *mut Evas_Object,
    mut next: impl FnMut(*mut Evas_Object) -> *mut Evas_Object,
    mut select: impl FnMut(*mut Evas_Object),
) {
    if value < 0 || length <= value as u32 {
        return;
    }
    let mut cursor = cursor();
    for _ in 0..value {
        if cursor.is_null() {
            return;
        }
        cursor = next(cursor);
    }
    if !cursor.is_null() {
        select(cursor);
    }
}

fn count_chain(
    mut cursor: WidgetItem,
    mut next: impl FnMut(*mut Evas_Object) -> *mut Evas_Object,
) -> u32 {
    let mut count = 0;
    while cursor.is_set() {
        count += 1;
        let current = cursor.as_ffi();
        cursor = widget_item_from_efl(next(current));
    }
    count
}

impl_widget!(Menu);

impl Menu {
    pub fn selected(&self) -> WidgetItem {
        if !self.is_set() {
            return WidgetItem::default();
        }
        widget_item_from_efl(unsafe { elm_menu_selected_item_get(self.as_raw()) })
    }
    pub(crate) fn first(&self) -> WidgetItem {
        if !self.is_set() {
            return WidgetItem::default();
        }
        widget_item_from_efl(unsafe { elm_menu_first_item_get(self.as_raw()) })
    }
}

impl InputExt<i32> for Menu {
    fn value(&self) -> i32 {
        let selected = self.selected();
        if !selected.is_set() {
            return -1;
        }
        unsafe { elm_menu_item_index_get(selected.as_ffi()) as i32 }
    }
    fn set_value(&self, value: i32) {
        if !self.is_set() {
            return;
        }
        select_nth(
            value,
            self.length(),
            || self.first().as_ffi(),
            |item| unsafe { elm_menu_item_next_get(item) },
            |item| unsafe { elm_menu_item_selected_set(item, true as Eina_Bool) },
        );
    }
}

impl SelectorExt for Menu {
    fn add(&self, label: &str) -> WidgetItem {
        self.append(label, label, |wgt| wgt.call_signal(Signal::Selected))
    }
    fn try_add(&self, label: &str) -> EflResult<WidgetItem> {
        if !self.is_set() {
            return Err(EflError::empty_widget("Menu::try_add"));
        }
        label.to_cstring()?;
        Ok(self.append(label, label, |wgt| wgt.call_signal(Signal::Selected)))
    }
    fn length(&self) -> u32 {
        if !self.is_set() {
            return 0;
        }
        count_chain(self.first(), |item| unsafe { elm_menu_item_next_get(item) })
    }
    fn clear(&self) {
        if !self.is_set() {
            return;
        }
        let mut temp = self.first();
        while temp.is_set() {
            let next = widget_item_from_efl(unsafe { elm_menu_item_next_get(temp.as_ffi()) });
            temp.del();
            temp = next;
        }
    }
}

impl MenuExt for Menu {}

impl_widget!(List);

impl List {
    pub fn selected(&self) -> WidgetItem {
        if !self.is_set() {
            return WidgetItem::default();
        }
        widget_item_from_efl(unsafe { elm_list_selected_item_get(self.as_raw()) })
    }
    pub(crate) fn first(&self) -> WidgetItem {
        if !self.is_set() {
            return WidgetItem::default();
        }
        widget_item_from_efl(unsafe { elm_list_first_item_get(self.as_raw()) })
    }
}

impl InputExt<i32> for List {
    fn value(&self) -> i32 {
        if self.length() == 0 {
            return -1;
        }
        let selected = self.selected();
        if !selected.is_set() {
            return -1;
        }
        item_index(selected.as_ffi(), self.first().as_ffi(), |item| unsafe {
            elm_list_item_next(item)
        })
    }
    fn set_value(&self, value: i32) {
        if !self.is_set() {
            return;
        }
        select_nth(
            value,
            self.length(),
            || self.first().as_ffi(),
            |item| unsafe { elm_list_item_next(item) },
            |item| unsafe { elm_list_item_selected_set(item, true as Eina_Bool) },
        );
    }
}
impl SelectorExt for List {
    fn add(&self, label: &str) -> WidgetItem {
        self.add_item(label, label, |_| {})
    }
    fn try_add(&self, label: &str) -> EflResult<WidgetItem> {
        if !self.is_set() {
            return Err(EflError::empty_widget("List::try_add"));
        }
        label.to_cstring()?;
        Ok(self.add_item(label, label, |_| {}))
    }
    fn length(&self) -> u32 {
        if !self.is_set() {
            return 0;
        }
        count_chain(self.first(), |item| unsafe { elm_list_item_next(item) })
    }
    fn clear(&self) {
        if !self.is_set() {
            return;
        }
        unsafe { elm_list_clear(self.as_raw()) };
    }
}
impl ListExt for List {}

impl_widget!(SegmentControl);

impl SegmentControl {
    pub(crate) fn selected(&self) -> WidgetItem {
        if !self.is_set() {
            return WidgetItem::default();
        }
        widget_item_from_efl(unsafe { elm_segment_control_item_selected_get(self.as_raw()) })
    }
}

impl SegmentControlExt for SegmentControl {}
impl InputExt<i32> for SegmentControl {
    fn value(&self) -> i32 {
        let selected = self.selected();
        if !selected.is_set() {
            return -1;
        }
        unsafe { elm_segment_control_item_index_get(selected.as_ffi()) as i32 }
    }
    fn set_value(&self, value: i32) {
        if !self.is_set() {
            return;
        }
        unsafe {
            elm_segment_control_item_selected_set(
                elm_segment_control_item_get(self.as_raw(), value),
                true as Eina_Bool,
            )
        };
    }
}
impl SelectorExt for SegmentControl {
    fn add(&self, label: &str) -> WidgetItem {
        self.try_add(label).unwrap_or_else(|err| panic!("{err}"))
    }
    fn try_add(&self, label: &str) -> EflResult<WidgetItem> {
        if !self.is_set() {
            return Err(EflError::empty_widget("SegmentControl::try_add"));
        }
        let c_label = label.to_cstring()?;
        Ok(widget_item_from_efl(unsafe {
            elm_segment_control_item_add(
                self.as_raw(),
                Icon::new(self).with_standard(label).as_raw(),
                c_label.as_ptr(),
            )
        }))
    }
    fn length(&self) -> u32 {
        if !self.is_set() {
            return 0;
        }
        unsafe { elm_segment_control_item_count_get(self.as_raw()) as u32 }
    }

    fn clear(&self) {
        if !self.is_set() {
            return;
        }
        while self.length() > 0 {
            let item =
                widget_item_from_efl(unsafe { elm_segment_control_item_get(self.as_raw(), 0) });
            if !item.is_set() {
                break;
            }
            item.del();
        }
    }
}

impl_widget!(Diskselector);

impl Diskselector {
    fn selected(&self) -> WidgetItem {
        if !self.is_set() {
            return WidgetItem::default();
        }
        widget_item_from_efl(unsafe { elm_diskselector_selected_item_get(self.as_raw()) })
    }
    fn first(&self) -> WidgetItem {
        if !self.is_set() {
            return WidgetItem::default();
        }
        widget_item_from_efl(unsafe { elm_diskselector_first_item_get(self.as_raw()) })
    }
}

impl InputExt<i32> for Diskselector {
    fn value(&self) -> i32 {
        if self.length() == 0 {
            return -1;
        }
        let selected = self.selected();
        if !selected.is_set() {
            return -1;
        }
        item_index(selected.as_ffi(), self.first().as_ffi(), |item| unsafe {
            elm_diskselector_item_next_get(item)
        })
    }
    fn set_value(&self, value: i32) {
        if !self.is_set() {
            return;
        }
        select_nth(
            value,
            self.length(),
            || self.first().as_ffi(),
            |item| unsafe { elm_diskselector_item_next_get(item) },
            |item| unsafe { elm_diskselector_item_selected_set(item, true as Eina_Bool) },
        );
    }
}
impl SelectorExt for Diskselector {
    fn add(&self, label: &str) -> WidgetItem {
        self.try_add(label).unwrap_or_default()
    }
    fn try_add(&self, label: &str) -> EflResult<WidgetItem> {
        if !self.is_set() {
            return Err(EflError::empty_widget("Diskselector::try_add"));
        }
        let c_label = label.to_cstring()?;
        Ok(widget_item_from_efl(unsafe {
            elm_diskselector_item_append(
                self.as_raw(),
                c_label.as_ptr(),
                std::ptr::null_mut(),
                None,
                std::ptr::null(),
            )
        }))
    }
    fn length(&self) -> u32 {
        if !self.is_set() {
            return 0;
        }
        count_chain(self.first(), |item| unsafe {
            elm_diskselector_item_next_get(item)
        })
    }
    fn clear(&self) {
        if self.is_set() {
            unsafe { elm_diskselector_clear(self.as_raw()) };
        }
    }
}
impl DiskselectorExt for Diskselector {}

impl_widget!(Toolbar);

impl Toolbar {
    fn selected(&self) -> WidgetItem {
        if !self.is_set() {
            return WidgetItem::default();
        }
        widget_item_from_efl(unsafe { elm_toolbar_selected_item_get(self.as_raw()) })
    }
    fn first(&self) -> WidgetItem {
        if !self.is_set() {
            return WidgetItem::default();
        }
        widget_item_from_efl(unsafe { elm_toolbar_first_item_get(self.as_raw()) })
    }
}

impl InputExt<i32> for Toolbar {
    fn value(&self) -> i32 {
        if self.length() == 0 {
            return -1;
        }
        let selected = self.selected();
        if !selected.is_set() {
            return -1;
        }
        item_index(selected.as_ffi(), self.first().as_ffi(), |item| unsafe {
            elm_toolbar_item_next_get(item)
        })
    }
    fn set_value(&self, value: i32) {
        if !self.is_set() {
            return;
        }
        select_nth(
            value,
            self.length(),
            || self.first().as_ffi(),
            |item| unsafe { elm_toolbar_item_next_get(item) },
            |item| unsafe { elm_toolbar_item_selected_set(item, true as Eina_Bool) },
        );
    }
}
impl SelectorExt for Toolbar {
    fn add(&self, label: &str) -> WidgetItem {
        self.try_add(label).unwrap_or_default()
    }
    fn try_add(&self, label: &str) -> EflResult<WidgetItem> {
        if !self.is_set() {
            return Err(EflError::empty_widget("Toolbar::try_add"));
        }
        let c_label = label.to_cstring()?;
        Ok(widget_item_from_efl(unsafe {
            elm_toolbar_item_append(
                self.as_raw(),
                std::ptr::null(),
                c_label.as_ptr(),
                None,
                std::ptr::null(),
            )
        }))
    }
    fn length(&self) -> u32 {
        if !self.is_set() {
            return 0;
        }
        unsafe { elm_toolbar_items_count(self.as_raw()) }
    }
    fn clear(&self) {
        if !self.is_set() {
            return;
        }
        loop {
            let item = widget_item_from_efl(unsafe { elm_toolbar_first_item_get(self.as_raw()) });
            if !item.is_set() {
                break;
            }
            item.del();
        }
    }
}
impl ToolbarExt for Toolbar {}

impl_widget!(Genlist);

impl InputExt<i32> for Genlist {
    fn value(&self) -> i32 {
        if !self.is_set() {
            return -1;
        }
        let item = unsafe { elm_genlist_selected_item_get(self.as_raw()) };
        if item.is_null() {
            return -1;
        }
        // Genlist's index getter is 1-based; nth_item_get uses 0-based indexes.
        unsafe { elm_genlist_item_index_get(item) - 1 }
    }
    fn set_value(&self, value: i32) {
        if !self.is_set() || value < 0 {
            return;
        }
        let item = unsafe { elm_genlist_nth_item_get(self.as_raw(), value as u32) };
        if !item.is_null() {
            unsafe { elm_genlist_item_selected_set(item, true as Eina_Bool) };
        }
    }
}
impl SelectorExt for Genlist {
    fn add(&self, label: &str) -> WidgetItem {
        self.try_add(label).unwrap_or_default()
    }
    fn try_add(&self, label: &str) -> EflResult<WidgetItem> {
        if !self.is_set() {
            return Err(EflError::empty_widget("Genlist::try_add"));
        }
        let itc = genlist_label_class();
        if itc.is_null() {
            return Err(EflError::Other(
                "genlist_label_class returned null".to_string(),
            ));
        }
        let data = label.to_cstring()?.into_raw();
        let item = unsafe {
            elm_genlist_item_append(
                self.as_raw(),
                itc,
                data as *const c_void,
                std::ptr::null_mut(),
                Elm_Genlist_Item_Type_ELM_GENLIST_ITEM_NONE,
                None,
                std::ptr::null(),
            )
        };
        unsafe { elm_genlist_item_class_unref(itc) };
        Ok(widget_item_from_efl(item))
    }
    fn length(&self) -> u32 {
        if !self.is_set() {
            return 0;
        }
        unsafe { elm_genlist_items_count(self.as_raw()) }
    }
    fn clear(&self) {
        if self.is_set() {
            unsafe { elm_genlist_clear(self.as_raw()) };
        }
    }
}
impl GenlistExt for Genlist {}

impl_widget!(Gengrid);

impl InputExt<i32> for Gengrid {
    fn value(&self) -> i32 {
        if !self.is_set() {
            return -1;
        }
        let item = unsafe { elm_gengrid_selected_item_get(self.as_raw()) };
        if item.is_null() {
            return -1;
        }
        // Gengrid reports positions starting at one; nth_item_get is zero-based.
        unsafe { elm_gengrid_item_index_get(item) - 1 }
    }
    fn set_value(&self, value: i32) {
        if !self.is_set() || value < 0 {
            return;
        }
        let item = unsafe { elm_gengrid_nth_item_get(self.as_raw(), value as u32) };
        if !item.is_null() {
            unsafe { elm_gengrid_item_selected_set(item, true as Eina_Bool) };
        }
    }
}
impl SelectorExt for Gengrid {
    fn add(&self, label: &str) -> WidgetItem {
        self.try_add(label).unwrap_or_default()
    }
    fn try_add(&self, label: &str) -> EflResult<WidgetItem> {
        if !self.is_set() {
            return Err(EflError::empty_widget("Gengrid::try_add"));
        }
        let itc = gengrid_label_class();
        if itc.is_null() {
            return Err(EflError::Other(
                "gengrid_label_class returned null".to_string(),
            ));
        }
        let data = label.to_cstring()?.into_raw();
        let item = unsafe {
            elm_gengrid_item_append(
                self.as_raw(),
                itc,
                data as *const c_void,
                None,
                std::ptr::null(),
            )
        };
        unsafe { elm_gengrid_item_class_unref(itc) };
        Ok(widget_item_from_efl(item))
    }
    fn length(&self) -> u32 {
        if !self.is_set() {
            return 0;
        }
        unsafe { elm_gengrid_items_count(self.as_raw()) }
    }
    fn clear(&self) {
        if self.is_set() {
            unsafe { elm_gengrid_clear(self.as_raw()) };
        }
    }
}
impl GengridExt for Gengrid {}

impl_widget!(Multibuttonentry);

impl InputExt<i32> for Multibuttonentry {
    fn value(&self) -> i32 {
        if !self.is_set() {
            return -1;
        }
        let selected = unsafe { elm_multibuttonentry_selected_item_get(self.as_raw()) };
        let first = unsafe { elm_multibuttonentry_first_item_get(self.as_raw()) };
        item_index(selected, first, |item| unsafe {
            elm_multibuttonentry_item_next_get(item)
        })
    }
    fn set_value(&self, value: i32) {
        if !self.is_set() {
            return;
        }
        let first = unsafe { elm_multibuttonentry_first_item_get(self.as_raw()) };
        select_nth(
            value,
            self.length(),
            || first,
            |item| unsafe { elm_multibuttonentry_item_next_get(item) },
            |item| unsafe { elm_multibuttonentry_item_selected_set(item, true as Eina_Bool) },
        );
    }
}
impl SelectorExt for Multibuttonentry {
    fn add(&self, label: &str) -> WidgetItem {
        self.try_add(label).unwrap_or_default()
    }
    fn try_add(&self, label: &str) -> EflResult<WidgetItem> {
        if !self.is_set() {
            return Err(EflError::empty_widget("Multibuttonentry::try_add"));
        }
        let c_label = label.to_cstring()?;
        Ok(widget_item_from_efl(unsafe {
            elm_multibuttonentry_item_append(
                self.as_raw(),
                c_label.as_ptr(),
                None,
                std::ptr::null_mut(),
            )
        }))
    }
    fn length(&self) -> u32 {
        if !self.is_set() {
            return 0;
        }
        eina_list_len(unsafe { elm_multibuttonentry_items_get(self.as_raw()) })
    }
    fn clear(&self) {
        if self.is_set() {
            unsafe { elm_multibuttonentry_clear(self.as_raw()) };
        }
    }
}
impl MultibuttonentryExt for Multibuttonentry {}

impl_widget!(Combobox);
impl TextExt for Combobox {}

impl InputExt<i32> for Combobox {
    fn value(&self) -> i32 {
        if !self.is_set() {
            return -1;
        }
        let item = unsafe { elm_genlist_selected_item_get(self.as_raw()) };
        if item.is_null() {
            return -1;
        }
        // Combobox uses the same 1-based Genlist item index.
        unsafe { elm_genlist_item_index_get(item) - 1 }
    }
    fn set_value(&self, value: i32) {
        if !self.is_set() || value < 0 {
            return;
        }
        let item = unsafe { elm_genlist_nth_item_get(self.as_raw(), value as u32) };
        if !item.is_null() {
            unsafe { elm_genlist_item_selected_set(item, true as Eina_Bool) };
        }
    }
}
impl SelectorExt for Combobox {
    fn add(&self, label: &str) -> WidgetItem {
        self.try_add(label).unwrap_or_default()
    }
    fn try_add(&self, label: &str) -> EflResult<WidgetItem> {
        if !self.is_set() {
            return Err(EflError::empty_widget("Combobox::try_add"));
        }
        let itc = genlist_label_class();
        if itc.is_null() {
            return Err(EflError::Other(
                "genlist_label_class returned null".to_string(),
            ));
        }
        let data = label.to_cstring()?.into_raw();
        let item = unsafe {
            elm_genlist_item_append(
                self.as_raw(),
                itc,
                data as *const c_void,
                std::ptr::null_mut(),
                Elm_Genlist_Item_Type_ELM_GENLIST_ITEM_NONE,
                None,
                std::ptr::null(),
            )
        };
        unsafe { elm_genlist_item_class_unref(itc) };
        Ok(widget_item_from_efl(item))
    }
    fn length(&self) -> u32 {
        if !self.is_set() {
            return 0;
        }
        unsafe { elm_genlist_items_count(self.as_raw()) }
    }
    fn clear(&self) {
        if self.is_set() {
            unsafe { elm_genlist_clear(self.as_raw()) };
        }
    }
}
impl ComboboxExt for Combobox {}

#[cfg(test)]
mod selector_index_tests {
    use super::*;

    fn chain(items: &[*mut Evas_Object]) -> impl FnMut(*mut Evas_Object) -> *mut Evas_Object + '_ {
        move |cursor| {
            items
                .iter()
                .position(|item| *item == cursor)
                .and_then(|index| items.get(index + 1).copied())
                .unwrap_or(std::ptr::null_mut())
        }
    }

    #[test]
    fn index_of_walks_until_the_selected_pointer() {
        let a = 1usize as *mut Evas_Object;
        let b = 2usize as *mut Evas_Object;
        let c = 3usize as *mut Evas_Object;
        let items = [a, b, c];
        assert_eq!(item_index(b, a, chain(&items)), 1);
        assert_eq!(item_index(std::ptr::null_mut(), a, chain(&items)), -1);
        assert_eq!(item_index(9usize as *mut Evas_Object, a, chain(&items)), -1);
    }

    #[test]
    fn select_nth_rejects_negative_and_past_the_end() {
        let a = 1usize as *mut Evas_Object;
        let mut chosen = None;
        select_nth(
            -1,
            1,
            || a,
            |_| std::ptr::null_mut(),
            |item| chosen = Some(item),
        );
        assert!(chosen.is_none());
        select_nth(
            0,
            1,
            || a,
            |_| std::ptr::null_mut(),
            |item| chosen = Some(item),
        );
        assert_eq!(chosen, Some(a));
        chosen = None;
        select_nth(
            1,
            1,
            || a,
            |_| std::ptr::null_mut(),
            |item| chosen = Some(item),
        );
        assert!(chosen.is_none());
        let mut fetched = false;
        select_nth(
            3,
            1,
            || {
                fetched = true;
                a
            },
            |_| std::ptr::null_mut(),
            |_| {},
        );
        assert!(!fetched);
    }

    #[test]
    fn count_chain_on_an_empty_handle_is_zero() {
        assert_eq!(
            count_chain(WidgetItem::default(), |_| std::ptr::null_mut()),
            0
        );
    }
}
