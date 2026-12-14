// Modified by Longbridge for gpui-fast.
use std::any::Any;

use crate::WindowsWindow;

pub(crate) fn graphics_context(window: &WindowsWindow) -> Option<Box<dyn Any>> {
    let renderer = window.state.renderer.try_borrow().ok()?;
    gpui_renderer_d3d11::fast::graphics_context(&renderer)
}
