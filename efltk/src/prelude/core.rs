use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Signal {
    #[default]
    Changed,
    Clicked,
    Selected,
    Unfocused,
}

impl AsRef<str> for Signal {
    fn as_ref(&self) -> &str {
        match self {
            Self::Changed => "changed",
            Self::Clicked => "clicked",
            Self::Selected => "selected",
            Self::Unfocused => "unfocused",
        }
    }
}

/// Horizontal and vertical alignment options for widgets.
///
/// Used to control how widgets are positioned within their parent containers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Align {
    #[default]
    Fill,
    Left,
    Center,
    Right,
}

impl From<Align> for f64 {
    fn from(align: Align) -> Self {
        match align {
            Align::Fill => -1.0,
            Align::Left => 0.0,
            Align::Center => 0.5,
            Align::Right => 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PanelOrient {
    #[default]
    Top = 0,
    Bottom,
    Left,
    Right,
}

impl From<PanelOrient> for Elm_Panel_Orient {
    fn from(orient: PanelOrient) -> Self {
        match orient {
            PanelOrient::Top => Elm_Panel_Orient_ELM_PANEL_ORIENT_TOP,
            PanelOrient::Bottom => Elm_Panel_Orient_ELM_PANEL_ORIENT_BOTTOM,
            PanelOrient::Left => Elm_Panel_Orient_ELM_PANEL_ORIENT_LEFT,
            PanelOrient::Right => Elm_Panel_Orient_ELM_PANEL_ORIENT_RIGHT,
        }
    }
}

/// How [`BgExt`] displays its image.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BgOption {
    Center,
    #[default]
    Scale,
    Stretch,
    Tile,
}

impl From<BgOption> for Elm_Bg_Option {
    fn from(option: BgOption) -> Self {
        match option {
            BgOption::Center => Elm_Bg_Option_ELM_BG_OPTION_CENTER,
            BgOption::Scale => Elm_Bg_Option_ELM_BG_OPTION_SCALE,
            BgOption::Stretch => Elm_Bg_Option_ELM_BG_OPTION_STRETCH,
            BgOption::Tile => Elm_Bg_Option_ELM_BG_OPTION_TILE,
        }
    }
}

/// Day of week for [`DayselectorExt`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Weekday {
    #[default]
    Sun,
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
}

impl From<Weekday> for Elm_Dayselector_Day {
    fn from(day: Weekday) -> Self {
        match day {
            Weekday::Sun => Elm_Dayselector_Day_ELM_DAYSELECTOR_SUN,
            Weekday::Mon => Elm_Dayselector_Day_ELM_DAYSELECTOR_MON,
            Weekday::Tue => Elm_Dayselector_Day_ELM_DAYSELECTOR_TUE,
            Weekday::Wed => Elm_Dayselector_Day_ELM_DAYSELECTOR_WED,
            Weekday::Thu => Elm_Dayselector_Day_ELM_DAYSELECTOR_THU,
            Weekday::Fri => Elm_Dayselector_Day_ELM_DAYSELECTOR_FRI,
            Weekday::Sat => Elm_Dayselector_Day_ELM_DAYSELECTOR_SAT,
        }
    }
}

/// Indicator/magnet position for [`ActionsliderExt`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ActionPos {
    None,
    Left,
    #[default]
    Center,
    Right,
    All,
}

impl From<ActionPos> for Elm_Actionslider_Pos {
    fn from(pos: ActionPos) -> Self {
        match pos {
            ActionPos::None => Elm_Actionslider_Pos_ELM_ACTIONSLIDER_NONE,
            ActionPos::Left => Elm_Actionslider_Pos_ELM_ACTIONSLIDER_LEFT,
            ActionPos::Center => Elm_Actionslider_Pos_ELM_ACTIONSLIDER_CENTER,
            ActionPos::Right => Elm_Actionslider_Pos_ELM_ACTIONSLIDER_RIGHT,
            ActionPos::All => Elm_Actionslider_Pos_ELM_ACTIONSLIDER_ALL,
        }
    }
}

/// Arrow corner for [`BubbleExt`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BubblePos {
    #[default]
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl From<BubblePos> for Elm_Bubble_Pos {
    fn from(pos: BubblePos) -> Self {
        match pos {
            BubblePos::TopLeft => Elm_Bubble_Pos_ELM_BUBBLE_POS_TOP_LEFT,
            BubblePos::TopRight => Elm_Bubble_Pos_ELM_BUBBLE_POS_TOP_RIGHT,
            BubblePos::BottomLeft => Elm_Bubble_Pos_ELM_BUBBLE_POS_BOTTOM_LEFT,
            BubblePos::BottomRight => Elm_Bubble_Pos_ELM_BUBBLE_POS_BOTTOM_RIGHT,
        }
    }
}

/// Animation used by [`FlipExt::go`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FlipMode {
    #[default]
    RotateY,
    RotateX,
    CubeLeft,
    PageLeft,
    CrossFade,
}

impl From<FlipMode> for Elm_Flip_Mode {
    fn from(mode: FlipMode) -> Self {
        match mode {
            FlipMode::RotateY => Elm_Flip_Mode_ELM_FLIP_ROTATE_Y_CENTER_AXIS,
            FlipMode::RotateX => Elm_Flip_Mode_ELM_FLIP_ROTATE_X_CENTER_AXIS,
            FlipMode::CubeLeft => Elm_Flip_Mode_ELM_FLIP_CUBE_LEFT,
            FlipMode::PageLeft => Elm_Flip_Mode_ELM_FLIP_PAGE_LEFT,
            FlipMode::CrossFade => Elm_Flip_Mode_ELM_FLIP_CROSS_FADE,
        }
    }
}

/// Cursor styles that can be set on widgets.
///
/// Controls the mouse cursor appearance when hovering over a widget.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Cursor {
    #[default]
    Hand2,
    Hand1,
    Hand3,
    Bogocity,
    Xterm,
}

impl AsRef<str> for Cursor {
    fn as_ref(&self) -> &str {
        match self {
            Self::Hand1 => "hand1",
            Self::Hand2 => "hand2",
            Self::Hand3 => "hand3",
            Self::Bogocity => "bogocity",
            Self::Xterm => "xterm",
        }
    }
}

/// Scrollbar visibility for [`ScrollerExt`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollPolicy {
    #[default]
    Auto,
    On,
    Off,
}

impl From<ScrollPolicy> for Elm_Scroller_Policy {
    fn from(policy: ScrollPolicy) -> Self {
        match policy {
            ScrollPolicy::Auto => Elm_Scroller_Policy_ELM_SCROLLER_POLICY_AUTO,
            ScrollPolicy::On => Elm_Scroller_Policy_ELM_SCROLLER_POLICY_ON,
            ScrollPolicy::Off => Elm_Scroller_Policy_ELM_SCROLLER_POLICY_OFF,
        }
    }
}

/// Trait for widgets that can have a horizontal or vertical orientation.
///
/// Widgets implementing this trait can be configured to display horizontally or vertically.
pub trait OrientExt: WidgetExt {
    fn with_horizontal(self, value: bool) -> Self;
}

/// Trait for widgets that can display and edit text.
///
/// Widgets implementing this trait can get and set their text content.
pub trait TextExt: WidgetExt {
    fn text(&self) -> String {
        if !self.is_set() {
            return String::new();
        }
        unsafe {
            let ptr = elm_object_part_text_get(self.as_raw(), std::ptr::null());
            match !ptr.is_null() {
                true => CStr::from_ptr(ptr).to_string_lossy().into_owned(),
                false => String::new(),
            }
        }
    }
    fn set_text(&self, text: &str) {
        self.set_part("default", text);
    }
    /// Sets widget text, returning an error for invalid strings or an empty widget.
    fn try_set_text(&self, text: &str) -> EflResult<()> {
        self.try_set_part("default", text)
    }
    fn with_text(self, text: &str) -> Self {
        self.set_text(text);
        self
    }
    /// Sets widget text and returns the widget, or an error on failure.
    fn try_with_text(self, text: &str) -> EflResult<Self> {
        self.try_set_text(text)?;
        Ok(self)
    }
}

/// Trait for widgets that edit a value of type `T`.
///
/// Only widgets whose native state is that value implement this trait.
/// `Button` and `Frame` do not: disabled and collapsed are not input values.
/// Callbacks live on [`WidgetExt`], so a widget does not need a value to
/// observe signals.
pub trait InputExt<T>: WidgetExt {
    fn value(&self) -> T;
    fn set_value(&self, value: T);
    fn with_value(self, value: T) -> Self {
        self.set_value(value);
        self
    }
}

/// Wraps a pointer returned directly by an EFL API.
/// Internal callers must ensure the pointer is null or live on the EFL main thread.
pub(crate) fn widget_from_efl<T: WidgetExt>(obj: *mut Evas_Object) -> T {
    // SAFETY: internal call sites pass pointers returned directly by EFL APIs.
    unsafe { T::from_raw(obj) }
}

/// Trait for all EFL widgets.
///
/// This is the base trait that all widgets implement.
/// Implementors must uphold the EFL object pointer invariants described by
/// [`WidgetExt::from_raw`].
///
/// # Safety
/// Implementations must only expose pointers to live objects from the current
/// EFL main thread, and must uphold the contract of `from_raw`.
pub unsafe trait WidgetExt: Sized + 'static {
    fn as_raw(&self) -> *mut Evas_Object;
    /// Wraps a raw EFL object pointer.
    ///
    /// # Safety
    /// `obj` must be null or a live `Evas_Object` on the current EFL thread.
    /// The pointer is registered in the live set. Do not pass an object that
    /// is already being deleted.
    unsafe fn from_raw(obj: *mut Evas_Object) -> Self;
    /// Returns `true` while this handle's pointer is in the thread-local live set.
    ///
    /// The address may still be stored after `del()` or parent deletion. Those
    /// operations remove it from the set first, and this method then returns
    /// `false`. Safe methods treat that missing entry as an empty handle.
    fn is_set(&self) -> bool;
    fn show(&self) {
        if !self.is_set() {
            return;
        }
        unsafe {
            evas_object_show(self.as_raw());
        };
    }
    /// Deletes the native object and invalidates every alias.
    ///
    /// The pointer is removed from the live set before `evas_object_del`, so
    /// re-entrant use from a delete callback sees an empty handle. Deleting a
    /// parent also removes child pointers while EFL deletes those children.
    fn del(&self) {
        if !self.is_set() {
            return;
        }
        delete_widget(self.as_raw());
    }
    fn with_callback<F: FnMut(Self) + 'static>(self, func: F) -> Self {
        self.set_callback(Signal::Changed, func);
        self
    }
    fn with_signal<F: FnMut(Self) + 'static>(self, sign: Signal, func: F) -> Self {
        self.set_callback(sign, func);
        self
    }
    fn set_callback<F: FnMut(Self) + 'static>(&self, sign: Signal, func: F) {
        if !self.is_set() {
            return;
        }
        install_widget_callback::<Self, F>(self.as_raw(), sign, func);
    }
    fn call_signal(&self, sign: Signal) {
        self.try_call_signal(sign)
            .unwrap_or_else(|err| panic!("{err}"));
    }
    /// Emits a signal, returning an error for an empty or deleted widget.
    fn try_call_signal(&self, sign: Signal) -> EflResult<()> {
        if !self.is_set() {
            return Err(EflError::empty_widget("WidgetExt::try_call_signal"));
        }
        let event = sign.as_ref().to_cstring()?;
        unsafe {
            evas_object_smart_callback_call(self.as_raw(), event.as_ptr(), std::ptr::null_mut());
        }
        Ok(())
    }
    fn do_callback(&self) {
        self.call_signal(Signal::Changed);
    }
    fn parent<T: WidgetExt>(&self) -> T {
        if !self.is_set() {
            return widget_from_efl(std::ptr::null_mut());
        }
        widget_from_efl(unsafe { efl_parent_get(self.as_raw()) })
    }
    fn set_weight(&self, x: bool, y: bool) {
        if !self.is_set() {
            return;
        }
        unsafe {
            evas_object_size_hint_weight_set(self.as_raw(), x as u8 as f64, y as u8 as f64);
        };
    }
    fn set_align(&self, x: Align, y: Align) {
        if !self.is_set() {
            return;
        }
        unsafe {
            evas_object_size_hint_align_set(self.as_raw(), f64::from(x), f64::from(y));
        };
    }
    fn set_icon(&self, value: &str) {
        if self.is_set() {
            crate::Icon::new(self).with_standard(value);
        }
    }
    fn window(&self) -> crate::Window {
        if !self.is_set() {
            return widget_from_efl(std::ptr::null_mut());
        }
        widget_from_efl::<crate::Window>(unsafe { elm_win_get(self.as_raw()) })
    }
    fn geometry(&self) -> (i32, i32, i32, i32) {
        if !self.is_set() {
            return (0, 0, 0, 0);
        }
        let (mut x, mut y, mut w, mut h) = (0, 0, 0, 0);
        unsafe { evas_object_geometry_get(self.as_raw(), &mut x, &mut y, &mut w, &mut h) };
        (x, y, w, h)
    }
    fn with_weight(self, x: bool, y: bool) -> Self {
        self.set_weight(x, y);
        self
    }
    fn with_align(self, x: Align, y: Align) -> Self {
        self.set_align(x, y);
        self
    }
    fn with_size(self, w: i32, h: i32) -> Self {
        if !self.is_set() {
            return self;
        }
        unsafe {
            evas_object_size_hint_min_set(self.as_raw(), w, h);
            evas_object_size_hint_max_set(self.as_raw(), w, h);
            evas_object_resize(self.as_raw(), w, h);
        };
        self.set_weight(w == -1, h == -1);
        self
    }
    fn with_min_size(self, w: i32, h: i32) -> Self {
        if !self.is_set() {
            return self;
        }
        unsafe {
            evas_object_size_hint_min_set(self.as_raw(), w, h);
            evas_object_resize(self.as_raw(), w, h);
        };
        self
    }
    fn with_icon(self, value: &str) -> Self {
        self.set_icon(value);
        self
    }
    fn with_tooltip(self, value: &str) -> Self {
        self.set_tooltip(value);
        self
    }
    fn set_tooltip(&self, value: &str) {
        self.try_set_tooltip(value)
            .unwrap_or_else(|err| panic!("{err}"));
    }
    /// Sets widget tooltip, returning an error for invalid strings or an empty widget.
    fn try_set_tooltip(&self, value: &str) -> EflResult<()> {
        if !self.is_set() {
            return Err(EflError::empty_widget("WidgetExt::try_set_tooltip"));
        }
        let ctext = value.to_cstring()?;
        unsafe { elm_object_tooltip_text_set(self.as_raw(), ctext.as_ptr()) }
        Ok(())
    }
    /// Sets widget tooltip and returns the widget, or an error on failure.
    fn try_with_tooltip(self, value: &str) -> EflResult<Self> {
        self.try_set_tooltip(value)?;
        Ok(self)
    }
    fn with_cursor(self, cursor: Cursor) -> Self {
        self.set_cursor(cursor);
        self
    }
    fn set_cursor(&self, cursor: Cursor) -> bool {
        self.try_set_cursor(cursor).unwrap_or(false)
    }
    /// Sets widget cursor, returning an error for invalid cursor names or an empty widget.
    fn try_set_cursor(&self, cursor: Cursor) -> EflResult<bool> {
        if !self.is_set() {
            return Err(EflError::empty_widget("WidgetExt::try_set_cursor"));
        }
        let name = cursor.as_ref().to_cstring()?;
        let result = unsafe { elm_object_cursor_set(self.as_raw(), name.as_ptr()) != 0 };
        Ok(result)
    }
    /// Sets widget cursor and returns the widget, or an error on failure.
    fn try_with_cursor(self, cursor: Cursor) -> EflResult<Self> {
        self.try_set_cursor(cursor)?;
        Ok(self)
    }
    fn with_disabled(self, disabled: bool) -> Self {
        self.set_disabled(disabled);
        self
    }
    fn set_disabled(&self, disabled: bool) {
        if !self.is_set() {
            return;
        }
        unsafe { elm_object_disabled_set(self.as_raw(), disabled as Eina_Bool) }
    }
    fn disabled(&self) -> bool {
        if !self.is_set() {
            return false;
        }
        unsafe { elm_object_disabled_get(self.as_raw()) != 0 }
    }
    fn with_defaults(self) -> Self {
        self.with_align(Align::Fill, Align::Fill)
            .with_weight(true, true)
            .with_focus(false)
    }
    fn set_part(&self, part: &str, text: &str) {
        self.try_set_part(part, text)
            .unwrap_or_else(|err| panic!("{err}"));
    }
    /// Sets text in a widget part, returning an error for invalid strings or an empty widget.
    fn try_set_part(&self, part: &str, text: &str) -> EflResult<()> {
        if !self.is_set() {
            return Err(EflError::empty_widget("WidgetExt::try_set_part"));
        }
        let c_part = part.to_cstring()?;
        let c_text = text.to_cstring()?;
        let c_part_ptr = if part.is_empty() {
            std::ptr::null()
        } else {
            c_part.as_ptr()
        };
        let c_text_ptr = if text.is_empty() {
            std::ptr::null()
        } else {
            c_text.as_ptr()
        };
        unsafe { elm_object_part_text_set(self.as_raw(), c_part_ptr, c_text_ptr) };
        Ok(())
    }

    fn with_part(self, part: &str, text: &str) -> Self {
        self.set_part(part, text);
        self
    }
    /// Sets text in a widget part and returns the widget, or an error on failure.
    fn try_with_part(self, part: &str, text: &str) -> EflResult<Self> {
        self.try_set_part(part, text)?;
        Ok(self)
    }
    fn focus(&self) -> bool {
        self.is_set() && unsafe { elm_object_focus_get(self.as_raw()) != 0 }
    }
    fn with_focus(self, value: bool) -> Self {
        if self.is_set() {
            unsafe { elm_object_focus_set(self.as_raw(), value as Eina_Bool) };
        }
        self
    }
    fn with_content(self, obj: &impl WidgetExt, value: &str) -> Self {
        self.set_content(obj, value);
        self
    }
    fn set_content(&self, obj: &impl WidgetExt, value: &str) {
        self.try_set_content(obj, value)
            .unwrap_or_else(|err| panic!("{err}"));
    }
    /// Sets content in a widget part, returning an error for invalid strings or an empty widget.
    fn try_set_content(&self, obj: &impl WidgetExt, value: &str) -> EflResult<()> {
        if !self.is_set() {
            return Err(EflError::empty_widget("WidgetExt::try_set_content"));
        }
        if !obj.is_set() {
            return Err(EflError::empty_widget("WidgetExt::try_set_content"));
        }
        let ctext = value.to_cstring()?;
        unsafe { elm_object_part_content_set(self.as_raw(), ctext.as_ptr(), obj.as_raw()) }
        obj.show();
        Ok(())
    }
    /// Sets content in a widget part and returns the widget, or an error on failure.
    fn try_with_content(self, obj: &impl WidgetExt, value: &str) -> EflResult<Self> {
        self.try_set_content(obj, value)?;
        Ok(self)
    }
    /// Returns whether `value` names a part that currently holds content.
    ///
    /// Part content is an `Evas_Object`, not an item. An empty or deleted
    /// handle returns `false`.
    fn content(&self, value: &str) -> bool {
        self.try_content(value).unwrap_or(false)
    }
    /// Returns whether a part has content, or an error for an invalid part name
    /// or an empty widget.
    fn try_content(&self, value: &str) -> EflResult<bool> {
        if !self.is_set() {
            return Err(EflError::empty_widget("WidgetExt::try_content"));
        }
        let ctext = value.to_cstring()?;
        Ok(unsafe { !elm_object_part_content_get(self.as_raw(), ctext.as_ptr()).is_null() })
    }
}
