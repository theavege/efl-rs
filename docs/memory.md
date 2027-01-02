# Memory and Lifetimes

`efltk` widget values are lightweight handles around EFL-owned objects; the Rust
wrapper does not own the native widget allocation. Handles generated for widgets
are pure pointers. Liveness is a thread-local set of those pointers, not a flag
stored on the handle, so every alias observes the same object.

`del()` removes the pointer from that set and only then deletes the native
object. Every alias is therefore empty before EFL runs delete callbacks.
Containers own their child objects, so deleting a parent also deletes the
children; each child's delete notification removes its pointer too. The Rust
type system does not tie a child handle's lifetime to its parent. After either
kind of deletion, `is_set()` returns `false` even though the address is still
stored. A pointer missing from the set is an empty handle: safe methods do not
pass it to EFL.

Safe widget constructors register the pointer and its delete notification.
`WidgetItem::del()` does the same for items, before `elm_object_item_del`, and
invalidates every tracked alias. An item is an `ElmObjectItem`, not an
`Evas_Object`. Use `is_set()` when deciding whether to access a handle.

Extra per-object state does not live on the Rust handle. A second wrapper from
`from_raw` or `parent()` would otherwise see a different copy. That state is
stored in native object data, keyed by the object pointer.

## Callback ownership

Closures installed as widget callbacks are owned by the native object and freed
when it is deleted. If a callback deletes its widget or an ancestor, its closure
is released after the active callback returns. A `Timer` owns its callback;
`del()` or dropping the timer stops it and releases the closure. If a timer
callback returns `false`, its closure is released when the timer stops.
`Component::mount` returns a `Timer`; keep it alive while the component should
process events. Dropping it stops the poll. Deleting the parent widget also
stops it: the next tick sees the parent missing from the live set, returns
`false`, and drops the view before another `update`.

`WidgetItem` values are handles into their parent widget's item collection. The
parent owns the underlying item; removing the item or deleting the parent
invalidates the handle.

## Raw pointers

Raw-pointer constructors are `unsafe` because the caller must guarantee that a
pointer is null or points to a live object of the expected EFL type on the
current EFL thread. Widget constructors take an `Evas_Object`. Item constructors
take an `ElmObjectItem`. A non-null pointer is entered in the live set, and
later native deletion removes it. Prefer the safe widget constructors for
normal application code.
