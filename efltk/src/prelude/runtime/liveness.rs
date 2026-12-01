use super::*;

#[cfg(test)]
mod liveness_tests {
    use super::*;

    #[test]
    fn widget_invalidation_marks_all_handles_dead() {
        let obj = 1usize as *mut Evas_Object;
        let first = Rc::new(Cell::new(true));
        let alias = Rc::clone(&first);
        OBJECT_LIVENESS.with(|registry| {
            registry
                .borrow_mut()
                .insert(obj as usize, Rc::downgrade(&first));
        });

        invalidate_widget(obj);

        assert!(!first.get());
        assert!(!alias.get());
    }

    #[test]
    fn item_invalidation_marks_all_handles_dead() {
        let item_ptr = 2usize as *mut Evas_Object;
        let alive = Rc::new(Cell::new(true));
        let item = crate::WidgetItem(NonNull::new(item_ptr), PhantomData, Rc::clone(&alive));
        ITEM_LIVENESS.with(|registry| {
            registry.borrow_mut().insert(
                item_ptr as usize,
                ItemLiveness {
                    alive: Rc::downgrade(&alive),
                    callback_installed: true,
                },
            );
        });

        invalidate_item(item_ptr);

        assert!(!item.is_set());
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| item.as_raw())).is_err());
    }
}

unsafe extern "C" fn item_liveness_deleted(
    _data: *mut c_void,
    _widget: *mut Evas_Object,
    event_info: *mut c_void,
) {
    invalidate_item(event_info.cast::<Evas_Object>());
}

pub(crate) fn invalidate_item(item: *mut Evas_Object) {
    if let Some(alive) = ITEM_LIVENESS.with(|registry| {
        registry
            .borrow_mut()
            .remove(&(item as usize))
            .and_then(|item| item.alive.upgrade())
    }) {
        alive.set(false);
    }
}

impl crate::WidgetItem {
    pub fn as_raw(&self) -> *mut Evas_Object {
        assert!(self.is_set(), "Empty Evas_Object!");
        self.0.expect("Empty Evas_Object!").as_ptr()
    }
    /// Wraps a raw EFL item pointer.
    ///
    /// # Safety
    /// `obj` must be null or a live item pointer returned by EFL on the current
    /// EFL main thread. It must remain live while this wrapper is used.
    pub unsafe fn from_raw(obj: *mut Evas_Object) -> Self {
        Self(
            NonNull::new(obj),
            PhantomData,
            Rc::new(Cell::new(!obj.is_null())),
        )
    }
    fn from_efl(obj: *mut Evas_Object) -> Self {
        Self(NonNull::new(obj), PhantomData, item_liveness(obj))
    }
    /// Returns `true` while this handle refers to a live item.
    pub fn is_set(&self) -> bool {
        self.0.is_some() && self.2.get()
    }
    pub fn text(&self) -> String {
        unsafe {
            let ptr = elm_object_item_part_text_get(self.as_raw(), std::ptr::null());
            if !ptr.is_null() {
                CStr::from_ptr(ptr).to_string_lossy().into_owned()
            } else {
                String::new()
            }
        }
    }
    /// Deletes the native item and invalidates all tracked handles to it.
    pub fn del(&self) {
        if self.is_set() {
            let item = self.as_raw();
            unsafe { elm_object_item_del(item) };
            self.2.set(false);
            invalidate_item(item);
        }
    }
}

/// Wraps a pointer just returned by an EFL API. Internal callers must only pass
/// null or a live pointer owned by the current EFL main loop.
pub(crate) fn widget_item_from_efl(obj: *mut Evas_Object) -> crate::WidgetItem {
    crate::WidgetItem::from_efl(obj)
}

thread_local! {
    static OBJECT_LIVENESS: RefCell<HashMap<usize, Weak<Cell<bool>>>> =
        RefCell::new(HashMap::new());
    static ITEM_LIVENESS: RefCell<HashMap<usize, ItemLiveness>> =
        RefCell::new(HashMap::new());
}

struct ItemLiveness {
    alive: Weak<Cell<bool>>,
    callback_installed: bool,
}

pub(crate) fn widget_liveness(obj: *mut Evas_Object) -> Option<Rc<Cell<bool>>> {
    if obj.is_null() {
        return None;
    }

    OBJECT_LIVENESS.with(|registry| {
        let mut registry = registry.borrow_mut();
        let key = obj as usize;
        if let Some(alive) = registry.get(&key).and_then(Weak::upgrade) {
            return Some(alive);
        }

        let alive = Rc::new(Cell::new(true));
        registry.insert(key, Rc::downgrade(&alive));
        let callback_data = Box::into_raw(Box::new(Rc::clone(&alive))).cast::<c_void>();
        unsafe {
            evas_object_event_callback_add(
                obj,
                Evas_Callback_Type_EVAS_CALLBACK_DEL,
                Some(widget_deleted),
                callback_data,
            );
        }
        Some(alive)
    })
}

pub(crate) fn invalidate_widget(obj: *mut Evas_Object) {
    if obj.is_null() {
        return;
    }

    if let Some(alive) = OBJECT_LIVENESS.with(|registry| {
        registry
            .borrow_mut()
            .remove(&(obj as usize))
            .and_then(|alive| alive.upgrade())
    }) {
        alive.set(false);
    }
}

fn item_liveness(obj: *mut Evas_Object) -> Rc<Cell<bool>> {
    if obj.is_null() {
        return Rc::new(Cell::new(false));
    }
    let (alive, install_callback) = ITEM_LIVENESS.with(|registry| {
        let mut registry = registry.borrow_mut();
        let key = obj as usize;
        let item = registry.entry(key).or_insert_with(|| ItemLiveness {
            alive: Weak::new(),
            callback_installed: false,
        });
        let alive = item
            .alive
            .upgrade()
            .unwrap_or_else(|| Rc::new(Cell::new(true)));
        item.alive = Rc::downgrade(&alive);
        let install_callback = !item.callback_installed;
        item.callback_installed = true;
        (alive, install_callback)
    });
    if install_callback {
        unsafe {
            elm_object_item_del_cb_set(obj, Some(item_liveness_deleted));
        }
    }
    alive
}

unsafe extern "C" fn widget_deleted(
    data: *mut c_void,
    _evas: *mut Evas,
    object: *mut Evas_Object,
    _event_info: *mut c_void,
) {
    if data.is_null() {
        return;
    }
    let alive = unsafe { Box::from_raw(data as *mut Rc<Cell<bool>>) };
    alive.set(false);
    let _ = catch_callback_unwind("widget liveness cleanup", || {
        OBJECT_LIVENESS.with(|registry| {
            registry.borrow_mut().remove(&(object as usize));
        });
    });
}
