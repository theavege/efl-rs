use super::*;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Tm {
    pub sec: i32,
    pub min: i32,
    pub hour: i32,
    pub mday: i32,
    pub mon: i32,
    pub year: i32,
    pub wday: i32,
    pub yday: i32,
    pub isdst: i32,
    #[cfg(target_family = "unix")]
    pub gmtoff: i64,
    #[cfg(target_family = "unix")]
    pub zone: String,
}

impl Tm {
    pub fn to_tm(&self) -> tm {
        tm {
            tm_sec: self.sec,
            tm_min: self.min,
            tm_hour: self.hour,
            tm_mday: self.mday,
            tm_mon: self.mon,
            tm_year: self.year,
            tm_wday: self.wday,
            tm_yday: self.yday,
            tm_isdst: self.isdst,
            #[cfg(target_family = "unix")]
            tm_gmtoff: self.gmtoff,
            #[cfg(target_family = "unix")]
            tm_zone: std::ptr::null_mut(),
        }
    }
    pub fn from_tm(value: tm) -> Self {
        #[cfg(target_family = "unix")]
        let zone = unsafe {
            if !value.tm_zone.is_null() {
                std::ffi::CStr::from_ptr(value.tm_zone)
                    .to_string_lossy()
                    .into_owned()
            } else {
                String::new()
            }
        };
        Self {
            sec: value.tm_sec,
            min: value.tm_min,
            hour: value.tm_hour,
            mday: value.tm_mday,
            mon: value.tm_mon,
            year: value.tm_year,
            wday: value.tm_wday,
            yday: value.tm_yday,
            isdst: value.tm_isdst,
            #[cfg(target_family = "unix")]
            gmtoff: value.tm_gmtoff,
            #[cfg(target_family = "unix")]
            zone,
        }
    }
}

impl_widget!(Entry);

impl EntryExt for Entry {}
impl TextExt for Entry {}
impl InputExt<String> for Entry {
    fn value(&self) -> String {
        self.text()
    }
    fn set_value(&self, value: String) {
        self.set_text(&value);
    }
}

impl_widget!(Icon);
impl IconExt for Icon {}

impl_widget!(Image);
impl ImageExt for Image {}

impl_widget!(Label);

impl TextExt for Label {}
impl LabelExt for Label {}

impl_widget!(Separator);

impl OrientExt for Separator {
    fn with_horizontal(self, value: bool) -> Self {
        unsafe { elm_separator_horizontal_set(self.as_raw(), value as Eina_Bool) };
        self.set_weight(value, !value);
        self
    }
}
impl SeparatorExt for Separator {}

impl_widget!(ProgressBar);

impl ProgressBarExt for ProgressBar {}

impl_widget!(Radio);

impl InputExt<i32> for Radio {
    fn value(&self) -> i32 {
        unsafe { elm_radio_value_get(self.as_raw()) as i32 }
    }
    fn set_value(&self, value: i32) {
        unsafe { elm_radio_value_set(self.as_raw(), value) };
    }
}
impl TextExt for Radio {}
impl RadioExt for Radio {}

impl_widget!(Slider);
impl SliderExt for Slider {}
impl InputExt<f64> for Slider {
    fn value(&self) -> f64 {
        unsafe { elm_slider_value_get(self.as_raw()) }
    }
    fn set_value(&self, value: f64) {
        unsafe { elm_slider_value_set(self.as_raw(), value) };
    }
}
impl OrientExt for Slider {
    fn with_horizontal(self, value: bool) -> Self {
        unsafe { elm_slider_horizontal_set(self.as_raw(), value as Eina_Bool) };
        self.set_weight(value, !value);
        self
    }
}
impl RangerExt for Slider {
    fn set_range(&self, min: f64, max: f64) {
        unsafe { elm_slider_min_max_set(self.as_raw(), min, max) };
    }
    fn set_step(&self, value: f64) {
        unsafe { elm_slider_step_set(self.as_raw(), value) };
    }
    fn try_with_format(self, format: &str) -> EflResult<Self> {
        if !self.is_set() {
            return Err(EflError::empty_widget("Slider::try_with_format"));
        }
        let cformat = format.to_cstring()?;
        unsafe { elm_slider_unit_format_set(self.as_raw(), cformat.as_ptr()) };
        Ok(self)
    }
}

impl_widget!(Spinner);
impl SpinnerExt for Spinner {}
impl InputExt<f64> for Spinner {
    fn set_value(&self, value: f64) {
        unsafe { elm_spinner_value_set(self.as_raw(), value) };
    }
    fn value(&self) -> f64 {
        unsafe { elm_spinner_value_get(self.as_raw()) }
    }
}
impl RangerExt for Spinner {
    fn set_range(&self, min: f64, max: f64) {
        unsafe { elm_spinner_min_max_set(self.as_raw(), min, max) };
    }
    fn set_step(&self, step: f64) {
        unsafe { elm_spinner_step_set(self.as_raw(), step) };
    }
    fn try_with_format(self, format: &str) -> EflResult<Self> {
        if !self.is_set() {
            return Err(EflError::empty_widget("Spinner::try_with_format"));
        }
        let cformat = format.to_cstring()?;
        unsafe { elm_spinner_label_format_set(self.as_raw(), cformat.as_ptr()) };
        Ok(self)
    }
}

impl_widget!(Button);

impl TextExt for Button {}
impl InputExt<bool> for Button {
    fn value(&self) -> bool {
        self.disabled()
    }
    fn set_value(&self, value: bool) {
        self.set_disabled(value);
    }
}
impl ButtonExt for Button {}

impl_widget!(Check);

impl InputExt<bool> for Check {
    fn set_value(&self, value: bool) {
        unsafe { elm_check_state_set(self.as_raw(), value as Eina_Bool) };
    }
    fn value(&self) -> bool {
        unsafe { elm_check_state_get(self.as_raw()) != 0 }
    }
}
impl TextExt for Check {}
impl CheckExt for Check {}

impl_widget!(Calendar);
impl CalendarExt for Calendar {}

impl_widget!(Clock);
impl ClockExt for Clock {}

impl_widget!(FileSelector);
impl FileSelExt for FileSelector {}

impl_widget!(FileEntry);
impl FileEntryExt for FileEntry {}

impl_widget!(ColorSelector);
impl ColorSelExt for ColorSelector {}
impl InputExt<(i32, i32, i32, i32)> for ColorSelector {
    fn value(&self) -> (i32, i32, i32, i32) {
        let (mut r, mut g, mut b, mut a) = (0, 0, 0, 0);
        if self.is_set() {
            unsafe { elm_colorselector_color_get(self.as_raw(), &mut r, &mut g, &mut b, &mut a) };
        }
        (r, g, b, a)
    }
    fn set_value(&self, value: (i32, i32, i32, i32)) {
        if self.is_set() {
            unsafe {
                elm_colorselector_color_set(self.as_raw(), value.0, value.1, value.2, value.3)
            };
        }
    }
}

impl_widget!(Bg);
impl BgExt for Bg {}

impl_widget!(Photo);
impl PhotoExt for Photo {}

impl_widget!(Datetime);
impl DatetimeExt for Datetime {}
impl InputExt<Tm> for Datetime {
    fn value(&self) -> Tm {
        DatetimeExt::value(self)
    }
    fn set_value(&self, value: Tm) {
        DatetimeExt::set_value(self, value);
    }
}

impl_widget!(Hoversel);
impl TextExt for Hoversel {}
impl HoverselExt for Hoversel {}

impl_widget!(Ctxpopup);
impl CtxpopupExt for Ctxpopup {}

impl_widget!(Index);
impl IndexExt for Index {}

impl_widget!(Dayselector);
impl DayselectorExt for Dayselector {}

impl_widget!(Actionslider);
impl TextExt for Actionslider {}
impl ActionsliderExt for Actionslider {}

#[cfg(feature = "photocam")]
impl_widget!(Photocam);
#[cfg(feature = "photocam")]
impl PhotocamExt for Photocam {}

impl_widget!(Slideshow);
impl SlideshowExt for Slideshow {}

#[cfg(feature = "map")]
impl_widget!(Map);
#[cfg(feature = "map")]
impl MapExt for Map {}

#[cfg(feature = "video")]
impl_widget!(Video);
#[cfg(feature = "video")]
impl VideoExt for Video {}

#[cfg(feature = "web")]
impl_widget!(Web);
#[cfg(feature = "web")]
impl WebExt for Web {}

#[cfg(feature = "game")]
impl_widget!(Glview);
#[cfg(feature = "game")]
impl GlviewExt for Glview {}
