// Modified by Longbridge for gpui-fast.
use std::any::Any;

use crate::window::MacWindow;

pub(crate) fn graphics_context(window: &MacWindow) -> Option<Box<dyn Any>> {
    Some(window.0.try_lock()?.renderer.graphics_context())
}
