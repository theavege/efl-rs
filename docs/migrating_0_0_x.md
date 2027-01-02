# Migrating from 0.0.x to 0.1.0

This guide records the intended migration for the first stable release. Review
it against the final 0.1.0 changelog before upgrading: the release has not yet
been cut.

## Check fallible operations

Use `try_*` methods when values come from users, configuration, or other
untrusted input. In particular, C strings cannot contain NUL bytes, and fallible
methods return `EflResult<T>` instead of panicking during conversion. Match
`EflError` or propagate it with `?`.

## Keep objects on the EFL thread

Widget, timer, and item wrappers are `!Send` and `!Sync`. Code that previously
moved widget references between threads should send data instead and use
`spawn_main` to schedule UI updates on the event-loop thread.

## Retain callback owners

Keep `Timer` handles alive for as long as their callbacks should run.
`Component::mount` returns a `Timer`; dropping or stopping it releases the
callback state. Widget callbacks are released when the native widget is deleted.

## Raw-pointer construction

Raw-pointer constructors are `unsafe`. Existing integrations using `from_raw`
need an explicit safety argument that the pointer is valid, has the expected
EFL type, and is used only on the EFL main thread. `WidgetItem::from_raw` and
`WidgetItem::as_raw` take `*mut ElmObjectItem`, not `*mut Evas_Object`. Widget
`content` reports whether a part has content (`bool`); it does not return an
item.

## Button and frame values

`Button` is not an `InputExt<bool>`. `set_value(true)` used to disable the
button; call `set_disabled` instead. `Frame` collapse is `collapsed` /
`set_collapsed` / `with_collapsed`, not `value` / `set_value`. Callbacks
(`with_callback`, `with_signal`, `do_callback`) are on `WidgetExt`, so buttons
and frames still take them.

`Component::mount`'s timer stops when its parent widget is deleted. `handle`
returns `true` to request `update`.

## Verify selector behavior

Use `length()` for item counts and the corrected `clear()` implementations for
`List`, `Menu`, and `SegmentControl`. Check `is_set()` before using default
(empty) wrappers; use fallible methods when available.
