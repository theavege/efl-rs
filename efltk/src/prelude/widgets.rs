use super::*;

pub trait LabelExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe {
            let ptr = elm_label_add(prt.as_raw());
            elm_object_style_set(ptr, "marker".expect_cstring("LabelExt::new").as_ptr());
            elm_label_line_wrap_set(ptr, Elm_Wrap_Type_ELM_WRAP_WORD);
            ptr
        })
        .with_defaults();
        prt.add(&elm);
        elm
    }
}
/// Trait for spinner widgets.
///
/// Provides methods for creating and configuring spinner widgets.
pub trait SpinnerExt: RangerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_spinner_add(prt.as_raw()) })
            .with_defaults()
            .with_weight(true, false);
        prt.add(&elm);
        elm
    }
}

/// Trait for button widgets.
///
/// Provides methods for creating and configuring button widgets.
pub trait ButtonExt: TextExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_button_add(prt.as_raw()) })
            .with_defaults()
            .with_weight(true, false)
            .with_signal(Signal::Clicked, |wgt| wgt.call_signal(Signal::Changed));
        prt.add(&elm);
        elm
    }
    fn with_menu(prt: &impl ContainerExt, menu: crate::Menu) -> Self {
        Self::new(prt).with_cursor(Cursor::Hand1).with_callback({
            move |wgt| {
                let pos = wgt.geometry();
                menu.open(pos.0, pos.1 + pos.3);
            }
        })
    }
}

fn home_dir() -> String {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_default()
}

pub trait FileEntryExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_fileselector_entry_add(prt.as_raw()) });
        elm.set_inwin(true);
        elm.set_expandable(false);
        elm.set_folder_only(false);
        elm.set_path(&home_dir());
        prt.add(&elm);
        elm
    }
    fn set_inwin(&self, mode: bool) {
        unsafe { elm_fileselector_entry_inwin_mode_set(self.as_raw(), mode as Eina_Bool) };
    }
    fn set_expandable(&self, mode: bool) {
        unsafe { elm_fileselector_entry_expandable_set(self.as_raw(), mode as Eina_Bool) };
    }
    fn set_folder_only(&self, mode: bool) {
        unsafe { elm_fileselector_entry_folder_only_set(self.as_raw(), mode as Eina_Bool) };
    }
    fn set_path(&self, path: &str) {
        let c = path.expect_cstring("FileEntryExt::set_path");
        unsafe { elm_fileselector_current_name_set(self.as_raw(), c.as_ptr()) };
    }
}

/// Trait for check box widgets.
///
/// Provides methods for creating and configuring check box widgets.
pub trait CheckExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_check_add(prt.as_raw()) })
            .with_defaults()
            .with_weight(true, false);
        prt.add(&elm);
        elm
    }
}

/// Trait for range-based input widgets (Slider, Spinner).
///
/// Provides methods for widgets that have a numeric range and step values.
pub trait RangerExt: InputExt<f64> {
    fn set_step(&self, step: f64);
    fn set_range(&self, min: f64, max: f64);
    fn try_with_format(self, format: &str) -> EflResult<Self>
    where
        Self: Sized;
    fn with_format(self, format: &str) -> Self {
        self.try_with_format(format)
            .unwrap_or_else(|err| panic!("{err}"))
    }
    fn with_range(self, min: f64, max: f64) -> Self {
        self.set_range(min, max);
        self
    }
    fn with_step(self, step: f64) -> Self {
        self.set_step(step);
        self
    }
    /// Sets range and format, returning the widget or an error on failure.
    fn try_with_range_format(self, min: f64, max: f64, format: &str) -> EflResult<Self> {
        self.set_range(min, max);
        self.try_with_format(format)
    }
}

/// Trait for slider widgets.
///
/// Provides methods for creating and configuring slider widgets.
pub trait SliderExt: RangerExt + OrientExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_slider_add(prt.as_raw()) })
            .with_defaults()
            .with_horizontal(true);
        prt.add(&elm);
        elm
    }
}

/// Trait for calendar widgets.
///
/// Provides methods for creating and configuring calendar widgets.
pub trait CalendarExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe {
            let prt = elm_calendar_add(prt.as_raw());
            elm_calendar_selectable_set(prt, Elm_Calendar_Selectable_ELM_CALENDAR_SELECTABLE_DAY);
            prt
        })
        .with_defaults();
        prt.add(&elm);
        elm
    }
    fn set_value(&self, value: crate::Tm) {
        let mut tm_ = value.to_tm();
        unsafe { elm_calendar_selected_time_set(self.as_raw(), &mut tm_) };
    }
    fn value(&self) -> crate::Tm {
        let mut tm_ = crate::Tm::default().to_tm();
        unsafe { elm_calendar_selected_time_get(self.as_raw(), &mut tm_) };
        crate::Tm::from_tm(tm_)
    }
}

/// Trait for entry widgets.
///
/// Provides methods for creating and configuring text entry widgets.
pub trait EntryExt: InputExt<String> {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_entry_add(prt.as_raw()) })
            .with_defaults()
            .with_single_line(true)
            .with_scrollable(true);
        prt.add(&elm);
        elm
    }
    fn with_editable(self, value: bool) -> Self {
        unsafe { elm_entry_editable_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_scrollable(self, value: bool) -> Self {
        unsafe { elm_entry_scrollable_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_single_line(self, value: bool) -> Self {
        unsafe { elm_entry_single_line_set(self.as_raw(), value as Eina_Bool) };
        self.set_weight(true, !value);
        self
    }
    fn with_guide(self, guide: &str) -> Self {
        self.set_part("guide", guide);
        self
    }
    fn with_password(self, value: bool) -> Self {
        unsafe { elm_entry_password_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn set_file(&self, file_: &str) {
        let file = file_.expect_cstring("EntryExt::set_file");
        unsafe {
            elm_entry_file_set(
                self.as_raw(),
                file.as_ptr(),
                Elm_Text_Format_ELM_TEXT_FORMAT_MARKUP_UTF8,
            )
        };
    }
}

/// Trait for icon widgets.
///
/// Provides methods for creating and configuring icon widgets.
pub trait IconExt: WidgetExt {
    fn new(prt: &impl WidgetExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_icon_add(prt.as_raw()) });
        prt.set_content(&elm, "icon");
        elm
    }
    fn with_standard(self, value: &str) -> Self {
        let name = value.expect_cstring("IconExt::with_standard");
        unsafe { elm_icon_standard_set(self.as_raw(), name.as_ptr()) };
        self
    }
}

/// Trait for image widgets.
///
/// Loads a file (or EET group) into an Elementary image.
pub trait ImageExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_image_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_file(self, file: &str) -> Self {
        self.set_file(file);
        self
    }
    fn set_file(&self, file: &str) -> bool {
        if !self.is_set() {
            return false;
        }
        let cfile = file.expect_cstring("ImageExt::set_file");
        unsafe { elm_image_file_set(self.as_raw(), cfile.as_ptr(), std::ptr::null()) != 0 }
    }
    fn with_prescale(self, size: i32) -> Self {
        if self.is_set() {
            unsafe { elm_image_prescale_set(self.as_raw(), size) };
        }
        self
    }
    fn with_aspect_fixed(self, fixed: bool) -> Self {
        if self.is_set() {
            unsafe { elm_image_aspect_fixed_set(self.as_raw(), fixed as Eina_Bool) };
        }
        self
    }
    fn object_size(&self) -> (i32, i32) {
        let (mut w, mut h) = (0, 0);
        if self.is_set() {
            unsafe { elm_image_object_size_get(self.as_raw(), &mut w, &mut h) };
        }
        (w, h)
    }
}

/// Trait for separator widgets.
///
/// Provides methods for creating and configuring separator widgets.
pub trait SeparatorExt: OrientExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_separator_add(prt.as_raw()) })
            .with_defaults()
            .with_horizontal(true);
        prt.add(&elm);
        elm
    }
}

/// Trait for progress bar widgets.
///
/// Provides methods for creating and configuring progress bar widgets.
pub trait ProgressBarExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_progressbar_add(prt.as_raw()) })
            .with_defaults()
            .with_weight(true, false);
        prt.add(&elm);
        elm
    }
    fn value(&self) -> f64 {
        unsafe { elm_progressbar_value_get(self.as_raw()) }
    }
    fn set_value(&self, value: f64) {
        unsafe { elm_progressbar_value_set(self.as_raw(), value) };
    }
    fn with_format(self, value: &str) -> Self {
        let ctext = value.expect_cstring("ProgressBarExt::with_format");
        unsafe { elm_progressbar_unit_format_set(self.as_raw(), ctext.as_ptr()) };
        self
    }
}

/// Trait for radio button widgets.
///
/// Provides methods for creating and configuring radio button widgets.
pub trait RadioExt: InputExt<i32> + TextExt {
    fn from_items<F: FnMut(Self) + 'static + Clone>(
        prt: &impl ContainerExt,
        items: &[&str],
        func: F,
    ) -> Self {
        let elm = Self::new(prt);
        for (idx, item) in items.iter().enumerate() {
            if idx == 0 {
                elm.set_callback(Signal::Changed, func.clone());
                elm.set_state(idx as i32);
                elm.set_text(item);
                elm.set_icon(item);
            } else {
                elm.add_group(
                    &Self::new(prt)
                        .with_callback(func.clone())
                        .with_state(idx as i32)
                        .with_text(item)
                        .with_icon(item),
                );
            }
        }
        elm.set_value(0);
        elm
    }
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_radio_add(prt.as_raw()) })
            .with_defaults()
            .with_weight(true, false);
        prt.add(&elm);
        elm
    }
    fn add_group(&self, child: &Self) {
        unsafe { elm_radio_group_add(child.as_raw(), self.as_raw()) };
    }
    fn set_state(&self, state: i32) {
        unsafe { elm_radio_state_value_set(self.as_raw(), state) };
    }
    fn with_state(self, state: i32) -> Self {
        self.set_state(state);
        self
    }
}

/// Trait for segment control widgets.
///
/// Provides methods for creating and configuring segment control widgets.
pub trait SegmentControlExt: SelectorExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_segment_control_add(prt.as_raw()) })
            .with_defaults()
            .with_weight(true, false);
        prt.add(&elm);
        elm
    }
}

/// Trait for window widgets.
///
/// Provides methods for creating and configuring window widgets.
pub trait WindowExt: WidgetExt {
    fn new(id: &str, title: &str) -> Self {
        let c_id = id.expect_cstring("WindowExt::new id");
        let c_title = title.expect_cstring("WindowExt::new title");
        widget_from_efl::<Self>(unsafe {
            let ptr = elm_win_util_standard_add(c_id.as_ptr(), c_title.as_ptr());
            elm_win_autodel_set(ptr, true as Eina_Bool);
            ptr
        })
    }
    /// Creates a window, returning an error for invalid strings or a null EFL pointer.
    fn try_new(id: &str, title: &str) -> EflResult<Self> {
        let c_id = id.to_cstring()?;
        let c_title = title.to_cstring()?;
        let window = widget_from_efl::<Self>(unsafe {
            let ptr = elm_win_util_standard_add(c_id.as_ptr(), c_title.as_ptr());
            if !ptr.is_null() {
                elm_win_autodel_set(ptr, true as Eina_Bool);
            }
            ptr
        });
        if window.is_set() {
            Ok(window)
        } else {
            Err(EflError::null_widget("WindowExt::try_new"))
        }
    }
    fn with_center(self, value: bool) -> Self {
        unsafe { elm_win_center(self.as_raw(), value as Eina_Bool, value as Eina_Bool) }
        self
    }
}

/// Trait for widgets that can be updated with new values.
///
/// Provides a generic way to update widget values based on model changes.
pub trait Update<T>: WidgetExt {
    fn update(&self, value: T);
}

impl Update<i32> for crate::Radio {
    fn update(&self, value: i32) {
        if self.value() != value {
            self.set_value(value);
        };
    }
}

impl Update<&String> for crate::Entry {
    fn update(&self, value: &String) {
        if !self.focus() && self.text() != *value {
            self.set_text(value);
        };
    }
}

impl<T: RangerExt + 'static> Update<f64> for T {
    fn update(&self, value: f64) {
        if self.value() != value {
            self.set_value(value);
        };
    }
}

impl<T: SelectorExt + 'static> Update<i32> for T {
    fn update(&self, value: i32) {
        if (0..self.length() as i32).contains(&value) {
            self.set_value(value);
        };
    }
}

impl<T: SelectorExt + 'static> Update<(&[&str], i32)> for T {
    fn update(&self, value: (&[&str], i32)) {
        if self.length() != (value.0.len() as u32) {
            self.clear();
            self.add_items(value.0);
        }
        self.update(value.1);
    }
}

/// Trait for file selector widgets.
///
/// Provides methods for creating and configuring file selector widgets.
pub trait FileSelExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_fileselector_add(prt.as_raw()) })
            .with_folder_only(true)
            .with_expandable(false)
            .with_buttons_ok_cancel(false);
        prt.add(&elm);
        elm
    }
    fn set_path(&self, path: &str) {
        let c = path.expect_cstring("FileSelExt::set_path");
        unsafe { elm_fileselector_path_set(self.as_raw(), c.as_ptr()) };
    }
    fn with_path(self, path: &str) -> Self {
        self.set_path(path);
        self
    }
    fn path(&self) -> String {
        unsafe {
            let ptr = elm_fileselector_path_get(self.as_raw());
            match ptr.is_null() {
                true => String::new(),
                false => CStr::from_ptr(ptr).to_string_lossy().into_owned(),
            }
        }
    }
    fn selected(&self) -> String {
        unsafe {
            let ptr = elm_fileselector_selected_get(self.as_raw());
            match ptr.is_null() {
                true => String::new(),
                false => CStr::from_ptr(ptr).to_string_lossy().into_owned(),
            }
        }
    }
    fn set_selected(&self, path: &str) -> bool {
        let c = path.expect_cstring("FileSelExt::set_selected");
        unsafe { elm_fileselector_selected_set(self.as_raw(), c.as_ptr()) != 0 }
    }
    fn with_folder_only(self, value: bool) -> Self {
        unsafe { elm_fileselector_folder_only_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_is_save(self, value: bool) -> Self {
        unsafe { elm_fileselector_is_save_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_multi_select(self, value: bool) -> Self {
        unsafe { elm_fileselector_multi_select_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_hidden_visible(self, value: bool) -> Self {
        unsafe { elm_fileselector_hidden_visible_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_expandable(self, value: bool) -> Self {
        unsafe { elm_fileselector_expandable_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_buttons_ok_cancel(self, value: bool) -> Self {
        unsafe { elm_fileselector_buttons_ok_cancel_set(self.as_raw(), value as Eina_Bool) };
        self
    }
}

/// Trait for clock widgets.
///
/// Provides methods for creating and configuring clock widgets.
pub trait ClockExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_clock_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn value(&self) -> (i32, i32, i32) {
        let (mut hrs, mut min, mut sec) = (0, 0, 0);
        unsafe { elm_clock_time_get(self.as_raw(), &mut hrs, &mut min, &mut sec) };
        (hrs, min, sec)
    }
    fn set_value(&self, hrs: i32, min: i32, sec: i32) {
        unsafe { elm_clock_time_set(self.as_raw(), hrs, min, sec) };
    }
}

/// Trait for color selector widgets.
///
/// Provides methods for creating and configuring color selector widgets.
pub trait ColorSelExt: InputExt<(i32, i32, i32, i32)> {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_colorselector_add(prt.as_raw()) })
            .with_defaults()
            .with_signal(Signal::Changed, |wgt| wgt.call_signal(Signal::Selected));
        prt.add(&elm);
        elm
    }
}

/// Trait for background widgets.
pub trait BgExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_bg_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_color(self, r: i32, g: i32, b: i32) -> Self {
        self.set_color(r, g, b);
        self
    }
    fn set_color(&self, r: i32, g: i32, b: i32) {
        if self.is_set() {
            unsafe { elm_bg_color_set(self.as_raw(), r, g, b) };
        }
    }
    fn with_file(self, file: &str) -> Self {
        self.set_file(file);
        self
    }
    fn set_file(&self, file: &str) -> bool {
        if !self.is_set() {
            return false;
        }
        let cfile = file.expect_cstring("BgExt::set_file");
        unsafe { elm_bg_file_set(self.as_raw(), cfile.as_ptr(), std::ptr::null()) != 0 }
    }
    fn with_option(self, option: BgOption) -> Self {
        if self.is_set() {
            unsafe { elm_bg_option_set(self.as_raw(), Elm_Bg_Option::from(option)) };
        }
        self
    }
}

/// Trait for photo widgets.
pub trait PhotoExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_photo_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_file(self, file: &str) -> Self {
        self.set_file(file);
        self
    }
    fn set_file(&self, file: &str) -> bool {
        if !self.is_set() {
            return false;
        }
        let cfile = file.expect_cstring("PhotoExt::set_file");
        unsafe { elm_photo_file_set(self.as_raw(), cfile.as_ptr()) != 0 }
    }
    fn with_thumb_size(self, size: i32) -> Self {
        if self.is_set() {
            unsafe { elm_photo_size_set(self.as_raw(), size) };
        }
        self
    }
}

/// Trait for datetime widgets.
pub trait DatetimeExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_datetime_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn value(&self) -> crate::Tm {
        let mut tm_ = unsafe { std::mem::zeroed() };
        if self.is_set() {
            unsafe { elm_datetime_value_get(self.as_raw(), &mut tm_) };
        }
        crate::Tm::from_tm(tm_)
    }
    fn set_value(&self, value: crate::Tm) {
        if !self.is_set() {
            return;
        }
        let tm_ = value.to_tm();
        unsafe { elm_datetime_value_set(self.as_raw(), &tm_) };
    }
}

/// Trait for hoversel (dropdown) widgets.
pub trait HoverselExt: WidgetExt + TextExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_hoversel_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn add_item(&self, label: &str) -> crate::WidgetItem {
        if !self.is_set() {
            return crate::WidgetItem::default();
        }
        let c_label = label.expect_cstring("HoverselExt::add_item");
        widget_item_from_efl(unsafe {
            elm_hoversel_item_add(
                self.as_raw(),
                c_label.as_ptr(),
                std::ptr::null(),
                Elm_Icon_Type_ELM_ICON_NONE,
                None,
                std::ptr::null(),
            )
        })
    }
    fn length(&self) -> u32 {
        if !self.is_set() {
            return 0;
        }
        eina_list_len(unsafe { elm_hoversel_items_get(self.as_raw()) })
    }
    fn clear(&self) {
        if self.is_set() {
            unsafe { elm_hoversel_clear(self.as_raw()) };
        }
    }
    fn with_items(self, items: &[&str]) -> Self {
        for item in items {
            self.add_item(item);
        }
        self
    }
}

pub trait CtxpopupExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        widget_from_efl::<Self>(unsafe { elm_ctxpopup_add(prt.as_raw()) }).with_defaults()
    }
    fn add_item(&self, label: &str) -> crate::WidgetItem {
        if !self.is_set() {
            return crate::WidgetItem::default();
        }
        let c_label = label.expect_cstring("CtxpopupExt::add_item");
        widget_item_from_efl(unsafe {
            elm_ctxpopup_item_append(
                self.as_raw(),
                c_label.as_ptr(),
                std::ptr::null_mut(),
                None,
                std::ptr::null(),
            )
        })
    }
    fn dismiss(&self) {
        if self.is_set() {
            unsafe { elm_ctxpopup_dismiss(self.as_raw()) };
        }
    }
    fn with_items(self, items: &[&str]) -> Self {
        for item in items {
            self.add_item(item);
        }
        self
    }
}

/// Trait for index (fast-scroll letter) widgets.
pub trait IndexExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_index_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn add_item(&self, letter: &str) -> crate::WidgetItem {
        if !self.is_set() {
            return crate::WidgetItem::default();
        }
        let c_letter = letter.expect_cstring("IndexExt::add_item");
        widget_item_from_efl(unsafe {
            elm_index_item_append(self.as_raw(), c_letter.as_ptr(), None, std::ptr::null())
        })
    }
    fn go(&self) {
        if self.is_set() {
            unsafe { elm_index_level_go(self.as_raw(), 0) };
        }
    }
    fn clear(&self) {
        if self.is_set() {
            unsafe { elm_index_item_clear(self.as_raw()) };
        }
    }
    fn with_items(self, items: &[&str]) -> Self {
        for item in items {
            self.add_item(item);
        }
        self.go();
        self
    }
}

/// Trait for dayselector widgets.
pub trait DayselectorExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_dayselector_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn set_day(&self, day: Weekday, selected: bool) {
        if self.is_set() {
            unsafe {
                elm_dayselector_day_selected_set(
                    self.as_raw(),
                    Elm_Dayselector_Day::from(day),
                    selected as Eina_Bool,
                )
            };
        }
    }
    fn day_selected(&self, day: Weekday) -> bool {
        self.is_set()
            && unsafe {
                elm_dayselector_day_selected_get(self.as_raw(), Elm_Dayselector_Day::from(day)) != 0
            }
    }
}

/// Trait for actionslider widgets.
pub trait ActionsliderExt: TextExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_actionslider_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_indicator(self, pos: ActionPos) -> Self {
        if self.is_set() {
            unsafe {
                elm_actionslider_indicator_pos_set(self.as_raw(), Elm_Actionslider_Pos::from(pos))
            };
        }
        self
    }
    fn set_magnet(&self, pos: ActionPos) {
        if self.is_set() {
            unsafe {
                elm_actionslider_magnet_pos_set(self.as_raw(), Elm_Actionslider_Pos::from(pos))
            };
        }
    }
}

/// Trait for photocam (pannable photo) widgets.
#[cfg(feature = "photocam")]
pub trait PhotocamExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_photocam_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_file(self, file: &str) -> Self {
        self.set_file(file);
        self
    }
    fn set_file(&self, file: &str) -> bool {
        if !self.is_set() {
            return false;
        }
        let cfile = file.expect_cstring("PhotocamExt::set_file");
        unsafe {
            elm_photocam_file_set(self.as_raw(), cfile.as_ptr())
                == Evas_Load_Error_EVAS_LOAD_ERROR_NONE
        }
    }
    fn with_zoom(self, zoom: f64) -> Self {
        if self.is_set() {
            unsafe { elm_photocam_zoom_set(self.as_raw(), zoom) };
        }
        self
    }
}

/// Trait for slideshow widgets (image-file items).
pub trait SlideshowExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_slideshow_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn add_item(&self, file: &str) -> crate::WidgetItem {
        if !self.is_set() {
            return crate::WidgetItem::default();
        }
        let data = file.expect_cstring("SlideshowExt::add_item").into_raw();
        widget_item_from_efl(unsafe {
            elm_slideshow_item_add(
                self.as_raw(),
                slideshow_image_class(),
                data as *const c_void,
            )
        })
    }
    fn next(&self) {
        if self.is_set() {
            unsafe { elm_slideshow_next(self.as_raw()) };
        }
    }
    fn previous(&self) {
        if self.is_set() {
            unsafe { elm_slideshow_previous(self.as_raw()) };
        }
    }
    fn with_timeout(self, timeout: f64) -> Self {
        if self.is_set() {
            unsafe { elm_slideshow_timeout_set(self.as_raw(), timeout) };
        }
        self
    }
    fn clear(&self) {
        if self.is_set() {
            unsafe { elm_slideshow_clear(self.as_raw()) };
        }
    }
    fn length(&self) -> u32 {
        if !self.is_set() {
            return 0;
        }
        unsafe { elm_slideshow_count_get(self.as_raw()) }
    }
}

/// Trait for map widgets.
#[cfg(feature = "map")]
pub trait MapExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_map_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_zoom(self, zoom: i32) -> Self {
        if self.is_set() {
            unsafe { elm_map_zoom_set(self.as_raw(), zoom) };
        }
        self
    }
    fn zoom(&self) -> i32 {
        if !self.is_set() {
            return 0;
        }
        unsafe { elm_map_zoom_get(self.as_raw()) }
    }
    fn set_paused(&self, paused: bool) {
        if self.is_set() {
            unsafe { elm_map_paused_set(self.as_raw(), paused as Eina_Bool) };
        }
    }
}

/// Trait for video widgets.
#[cfg(feature = "video")]
pub trait VideoExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_video_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_file(self, file: &str) -> Self {
        self.set_file(file);
        self
    }
    fn set_file(&self, file: &str) -> bool {
        if !self.is_set() {
            return false;
        }
        let cfile = file.expect_cstring("VideoExt::set_file");
        unsafe { elm_video_file_set(self.as_raw(), cfile.as_ptr()) != 0 }
    }
    fn play(&self) {
        if self.is_set() {
            unsafe { elm_video_play(self.as_raw()) };
        }
    }
    fn pause(&self) {
        if self.is_set() {
            unsafe { elm_video_pause(self.as_raw()) };
        }
    }
    fn stop(&self) {
        if self.is_set() {
            unsafe { elm_video_stop(self.as_raw()) };
        }
    }
}

/// Trait for web widgets.
#[cfg(feature = "web")]
pub trait WebExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_web_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_url(self, url: &str) -> Self {
        self.set_url(url);
        self
    }
    fn set_url(&self, url: &str) -> bool {
        if !self.is_set() {
            return false;
        }
        let curl = url.expect_cstring("WebExt::set_url");
        unsafe { elm_web_url_set(self.as_raw(), curl.as_ptr()) != 0 }
    }
}
