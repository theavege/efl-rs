use efltk::prelude::*;
use efltk::{Box, Button, Gengrid, Genlist, Label, List, Timer, Window};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

struct DropFlag(Rc<Cell<bool>>);

impl Drop for DropFlag {
    fn drop(&mut self) {
        self.0.set(true);
    }
}

#[test]
fn fallible_text_and_window_apis_work_with_live_widgets() {
    assert!(matches!(
        Window::try_new("bad\0id", "title"),
        Err(EflError::NullByte(_))
    ));

    let timer_called = Rc::new(Cell::new(0));
    let timer_closure_dropped = Rc::new(Cell::new(false));
    let child_widget = Rc::new(RefCell::new(None));
    let selector_result = Rc::new(RefCell::new(None));
    let self_delete_returned = Rc::new(Cell::new(false));
    let self_delete_closure_dropped = Rc::new(Cell::new(false));
    let self_delete_dropped_during_callback = Rc::new(Cell::new(false));
    let parent_delete_returned = Rc::new(Cell::new(false));
    let parent_delete_closure_dropped = Rc::new(Cell::new(false));
    let parent_delete_dropped_during_callback = Rc::new(Cell::new(false));
    run_with_guard(|| {
        let window = Window::try_new("runtime-test", "Runtime test").unwrap();
        let label = Label::new(&window).try_with_text("ready").unwrap();
        assert_eq!(label.text(), "ready");

        assert!(matches!(
            label.try_set_text("bad\0text"),
            Err(EflError::NullByte(_))
        ));
        assert_eq!(label.text(), "ready");
        assert!(matches!(
            Label::default().try_set_text("text"),
            Err(EflError::EmptyWidget(_))
        ));

        let button_called = Rc::new(Cell::new(false));
        let button_closure_dropped = Rc::new(Cell::new(false));
        let button_drop_flag = DropFlag(Rc::clone(&button_closure_dropped));
        let button = Button::new(&window).with_callback({
            let button_called = Rc::clone(&button_called);
            move |_| {
                let _ = &button_drop_flag;
                button_called.set(true);
            }
        });
        button.do_callback();
        assert!(button_called.get());
        button.del();
        assert!(!button.is_set());
        assert!(button_closure_dropped.get());

        let self_delete_drop_flag = DropFlag(Rc::clone(&self_delete_closure_dropped));
        let self_delete_button = Button::new(&window).with_callback({
            let returned = Rc::clone(&self_delete_returned);
            let dropped = Rc::clone(&self_delete_closure_dropped);
            let dropped_during = Rc::clone(&self_delete_dropped_during_callback);
            move |button| {
                let _ = &self_delete_drop_flag;
                let returned = Rc::clone(&returned);
                let dropped = Rc::clone(&dropped);
                let dropped_during = Rc::clone(&dropped_during);
                button.del();
                dropped_during.set(dropped.get());
                returned.set(true);
            }
        });
        self_delete_button.do_callback();
        assert!(self_delete_returned.get());
        assert!(self_delete_closure_dropped.get());
        assert!(!self_delete_dropped_during_callback.get());

        let parent = Box::new(&window);
        let parent_delete_drop_flag = DropFlag(Rc::clone(&parent_delete_closure_dropped));
        let parent_delete_button = Button::new(&parent).with_callback({
            let returned = Rc::clone(&parent_delete_returned);
            let dropped = Rc::clone(&parent_delete_closure_dropped);
            let dropped_during = Rc::clone(&parent_delete_dropped_during_callback);
            move |_| {
                let _ = &parent_delete_drop_flag;
                let returned = Rc::clone(&returned);
                let dropped = Rc::clone(&dropped);
                let dropped_during = Rc::clone(&dropped_during);
                parent.del();
                dropped_during.set(dropped.get());
                returned.set(true);
            }
        });
        parent_delete_button.do_callback();
        assert!(parent_delete_returned.get());
        assert!(parent_delete_closure_dropped.get());
        assert!(!parent_delete_dropped_during_callback.get());
        assert!(!parent_delete_button.is_set());

        *child_widget.borrow_mut() = Some(label);
        let list = List::new(&window);
        let list_item = list.add("item");
        let genlist = Genlist::new(&window);
        let gengrid = Gengrid::new(&window);
        for index in 0..3 {
            let label = format!("item {index}");
            genlist.add(&label);
            gengrid.add(&label);
        }

        let timer_drop_flag = DropFlag(Rc::clone(&timer_closure_dropped));
        let timer_calls = Rc::clone(&timer_called);
        let selector_result_for_timer = Rc::clone(&selector_result);
        let timer = Timer::try_new(0.1, move || {
            let _ = &timer_drop_flag;
            timer_calls.set(timer_calls.get() + 1);
            let result = (|| {
                for index in 0..3 {
                    genlist.set_value(index);
                    if genlist.value() != index {
                        return Err(format!("genlist index round-trip failed at {index}"));
                    }
                    gengrid.set_value(index);
                    let gengrid_value = gengrid.value();
                    if gengrid_value != index {
                        return Err(format!(
                            "gengrid index round-trip failed at {index}: got {gengrid_value}"
                        ));
                    }
                }
                Ok(())
            })();
            list_item.del();
            let result = result.and_then(|()| {
                if list_item.is_set() {
                    Err("deleting a list item did not invalidate its handle".to_string())
                } else {
                    Ok(())
                }
            });
            *selector_result_for_timer.borrow_mut() = Some(result);
            exit();
            true
        })
        .unwrap();
        (window, timer)
    })
    .expect("EFL initialization failed");
    assert_eq!(timer_called.get(), 1);
    assert!(timer_closure_dropped.get());
    assert!(self_delete_returned.get());
    assert!(self_delete_closure_dropped.get());
    assert!(parent_delete_returned.get());
    assert!(parent_delete_closure_dropped.get());
    assert_eq!(selector_result.borrow_mut().take(), Some(Ok(())));
    assert!(!child_widget.borrow().as_ref().unwrap().is_set());
}
