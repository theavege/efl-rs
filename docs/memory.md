# Memory and Lifetimes

`efltk` widget values are lightweight handles around EFL-owned objects; the Rust
wrapper does not own the native widget allocation. `del()` deletes the native
object and invalidates every wrapper to it. EFL containers own their child
objects, so deleting a parent also invalidates handles to its children. The
Rust type system does not tie a child handle's lifetime to its parent; after
deletion, `is_set()` returns `false`.

Safe widget constructors track native deletion, and methods that require an
object reject invalidated handles (by returning an empty-widget error or
panicking, depending on the method). `WidgetItem::del()` also invalidates its
handle and all tracked aliases. Use `is_set()` when deciding whether to access
a handle.

## Callback ownership

Closures installed as widget callbacks are owned by the native object and freed
when it is deleted. If a callback deletes its widget or an ancestor, its closure
is released after the active callback returns. A `Timer` owns its callback;
`del()` or dropping the timer stops it and releases the closure. If a timer
callback returns `false`, its closure is released when the timer stops.
`Component::mount` returns a `Timer`; keep it alive while the component should
process events.

`WidgetItem` values are handles into their parent widget's item collection. The
parent owns the underlying item; removing the item or deleting the parent
invalidates the handle.

## Raw pointers

Raw-pointer constructors are `unsafe` because the caller must guarantee that a
pointer is null or points to a live object of the expected EFL type on the
current EFL thread, and that it remains valid while the wrapper is used. Prefer
the safe widget constructors for normal application code.
