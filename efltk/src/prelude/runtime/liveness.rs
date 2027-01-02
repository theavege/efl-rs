use super::*;
use crate::ElmObjectItem;
use std::collections::HashSet;

#[cfg(test)]
mod liveness_tests {
    use super::*;

    #[test]
    fn widget_missing_from_the_set_is_not_live() {
        let obj = 1usize as *mut Evas_Object;
        assert!(!widget_is_live(obj));
        LIVE_WIDGETS.with(|set| {
            set.borrow_mut().insert(obj as usize);
        });
        assert!(widget_is_live(obj));

        untrack_widget(obj);

        assert!(!widget_is_live(obj));
    }

    #[test]
    fn item_aliases_share_the_live_set() {
        let item_ptr = 2usize as *mut ElmObjectItem;
        let first = crate::WidgetItem(NonNull::new(item_ptr), PhantomData);
        let alias = first;
        assert!(!first.is_set());
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| first.as_raw())).is_err());

        LIVE_ITEMS.with(|set| {
            set.borrow_mut().insert(item_ptr as usize);
        });
        assert!(first.is_set());
        assert!(alias.is_set());
        assert_eq!(first.as_raw(), item_ptr);
        assert_eq!(alias.as_raw(), item_ptr);

        untrack_item(item_ptr);

        assert!(!first.is_set());
        assert!(!alias.is_set());
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| alias.as_raw())).is_err());
    }

    #[test]
    fn dying_pointer_is_not_tracked_again() {
        let obj = 3usize as *mut Evas_Object;
        DYING_WIDGETS.with(|set| {
            set.borrow_mut().insert(obj as usize);
        });
        remember_widget(obj);
        assert!(!widget_is_live(obj));
        DYING_WIDGETS.with(|set| {
            set.borrow_mut().clear();
        });
    }
}

thread_local! {
    static LIVE_WIDGETS: RefCell<HashSet<usize>> = RefCell::new(HashSet::new());
    static LIVE_ITEMS: RefCell<HashSet<usize>> = RefCell::new(HashSet::new());
    static DYING_WIDGETS: RefCell<HashSet<usize>> = RefCell::new(HashSet::new());
    static DYING_ITEMS: RefCell<HashSet<usize>> = RefCell::new(HashSet::new());
    static DELETE_DEPTH: Cell<usize> = const { Cell::new(0) };
}

struct DeleteGuard;

impl Drop for DeleteGuard {
    fn drop(&mut self) {
        DELETE_DEPTH.with(|depth| {
            depth.set(depth.get().saturating_sub(1));
            if depth.get() == 0 {
                DYING_WIDGETS.with(|set| set.borrow_mut().clear());
                DYING_ITEMS.with(|set| set.borrow_mut().clear());
            }
        });
    }
}

fn enter_delete() -> DeleteGuard {
    DELETE_DEPTH.with(|depth| {
        if depth.get() == 0 {
            DYING_WIDGETS.with(|set| set.borrow_mut().clear());
            DYING_ITEMS.with(|set| set.borrow_mut().clear());
        }
        depth.set(depth.get() + 1);
    });
    DeleteGuard
}

pub(crate) fn widget_is_live(obj: *mut Evas_Object) -> bool {
    !obj.is_null() && LIVE_WIDGETS.with(|set| set.borrow().contains(&(obj as usize)))
}

pub(crate) fn item_is_live(item: *mut ElmObjectItem) -> bool {
    !item.is_null() && LIVE_ITEMS.with(|set| set.borrow().contains(&(item as usize)))
}

fn remember_widget(obj: *mut Evas_Object) -> bool {
    if obj.is_null() || DYING_WIDGETS.with(|set| set.borrow().contains(&(obj as usize))) {
        return false;
    }
    LIVE_WIDGETS.with(|set| set.borrow_mut().insert(obj as usize))
}

/// Records a live object and arms the native delete notification once.
///
/// Null is ignored. A pointer already being deleted is not tracked again, so a
/// `from_raw` inside a delete callback cannot resurrect aliases.
pub(crate) fn track_widget(obj: *mut Evas_Object) {
    if !remember_widget(obj) {
        return;
    }
    unsafe {
        evas_object_event_callback_add(
            obj,
            Evas_Callback_Type_EVAS_CALLBACK_DEL,
            Some(widget_deleted),
            std::ptr::null_mut(),
        );
    }
}

pub(crate) fn untrack_widget(obj: *mut Evas_Object) {
    if obj.is_null() {
        return;
    }
    LIVE_WIDGETS.with(|set| {
        set.borrow_mut().remove(&(obj as usize));
    });
}

/// Removes `obj` from the live set, then deletes it.
///
/// The pointer is gone before `evas_object_del`, so every alias is already an
/// empty handle when EFL runs delete callbacks. Child objects are removed from
/// the set by their own delete notifications, which fire inside this call.
pub(crate) fn delete_widget(obj: *mut Evas_Object) {
    if !widget_is_live(obj) {
        return;
    }
    untrack_widget(obj);
    let _guard = enter_delete();
    DYING_WIDGETS.with(|set| {
        set.borrow_mut().insert(obj as usize);
    });
    unsafe { evas_object_del(obj) };
}

unsafe extern "C" fn widget_deleted(
    _data: *mut c_void,
    _evas: *mut Evas,
    object: *mut Evas_Object,
    _event_info: *mut c_void,
) {
    untrack_widget(object);
    if DELETE_DEPTH.with(|depth| depth.get()) > 0 {
        DYING_WIDGETS.with(|set| {
            set.borrow_mut().insert(object as usize);
        });
    }
}

fn remember_item(item: *mut ElmObjectItem) -> bool {
    if item.is_null() || DYING_ITEMS.with(|set| set.borrow().contains(&(item as usize))) {
        return false;
    }
    LIVE_ITEMS.with(|set| set.borrow_mut().insert(item as usize))
}

fn track_item(item: *mut ElmObjectItem) {
    if !remember_item(item) {
        return;
    }
    unsafe {
        elm_object_item_del_cb_set(item.cast(), Some(item_deleted));
    }
}

pub(crate) fn untrack_item(item: *mut ElmObjectItem) {
    if item.is_null() {
        return;
    }
    LIVE_ITEMS.with(|set| {
        set.borrow_mut().remove(&(item as usize));
    });
}

/// Drops an item from the live set. Used by every item delete callback.
pub(crate) fn note_item_deleted(item: *mut ElmObjectItem) {
    untrack_item(item);
    if item.is_null() {
        return;
    }
    if DELETE_DEPTH.with(|depth| depth.get()) > 0 {
        DYING_ITEMS.with(|set| {
            set.borrow_mut().insert(item as usize);
        });
    }
}

pub(crate) fn delete_item(item: *mut ElmObjectItem) {
    if !item_is_live(item) {
        return;
    }
    untrack_item(item);
    let _guard = enter_delete();
    DYING_ITEMS.with(|set| {
        set.borrow_mut().insert(item as usize);
    });
    unsafe { elm_object_item_del(item.cast()) };
}

unsafe extern "C" fn item_deleted(
    _data: *mut c_void,
    _widget: *mut Evas_Object,
    event_info: *mut c_void,
) {
    note_item_deleted(event_info.cast::<ElmObjectItem>());
}

impl crate::WidgetItem {
    /// Native item pointer.
    ///
    /// # Panics
    /// Panics when the handle is empty or the item is no longer in the live set.
    pub fn as_raw(&self) -> *mut ElmObjectItem {
        assert!(self.is_set(), "Empty WidgetItem!");
        self.0.expect("Empty WidgetItem!").as_ptr()
    }

    /// Bindgen spells `Elm_Object_Item` as `Evas_Object` when both are `Eo` typedefs.
    /// Call sites that cross the FFI boundary use this cast; Rust handles do not.
    pub(crate) fn as_ffi(&self) -> *mut Evas_Object {
        self.as_raw().cast()
    }

    /// Wraps a raw Elementary item pointer and registers it in the live set.
    ///
    /// # Safety
    /// `obj` must be null or a live `Elm_Object_Item` on the current EFL thread.
    /// An item is not an `Evas_Object`. Passing an object pointer is undefined.
    pub unsafe fn from_raw(obj: *mut ElmObjectItem) -> Self {
        track_item(obj);
        Self(NonNull::new(obj), PhantomData)
    }

    /// Returns `true` while this handle's pointer is in the live set.
    pub fn is_set(&self) -> bool {
        self.0
            .map(|ptr| item_is_live(ptr.as_ptr()))
            .unwrap_or(false)
    }

    pub fn text(&self) -> String {
        if !self.is_set() {
            return String::new();
        }
        unsafe {
            let ptr = elm_object_item_part_text_get(self.as_ffi(), std::ptr::null());
            if !ptr.is_null() {
                CStr::from_ptr(ptr).to_string_lossy().into_owned()
            } else {
                String::new()
            }
        }
    }

    /// Deletes the native item and invalidates every tracked alias.
    ///
    /// The pointer is removed from the live set before `elm_object_item_del`.
    pub fn del(&self) {
        if self.is_set() {
            delete_item(self.as_raw());
        }
    }
}

/// Wraps a pointer just returned by an EFL item API.
///
/// Internal callers must only pass null or a live item pointer. The generated
/// bindings expose that pointer as `*mut Evas_Object` because `Elm_Object_Item`
/// and `Evas_Object` are both `Eo` typedefs; it is still an item.
pub(crate) fn widget_item_from_efl(obj: *mut Evas_Object) -> crate::WidgetItem {
    unsafe { crate::WidgetItem::from_raw(obj.cast()) }
}
