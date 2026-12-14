// Modified by Longbridge for gpui-fast.
use std::any::Any;

use gpui_renderer_wgpu::WgpuRenderer;

pub(crate) fn graphics_context(renderer: Option<&WgpuRenderer>) -> Option<Box<dyn Any>> {
    Some(Box::new(renderer?.graphics_context()?))
}
