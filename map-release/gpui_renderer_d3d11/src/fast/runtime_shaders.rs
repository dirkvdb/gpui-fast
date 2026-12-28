// Modified by Longbridge for gpui-fast.
use std::{
    ffi::{CStr, CString},
    slice,
    sync::OnceLock,
};

use anyhow::{Context as _, Result};
use windows::{
    Win32::Graphics::Direct3D::{
        Fxc::{D3DCOMPILE_OPTIMIZATION_LEVEL3, D3DCompile},
        ID3DBlob, ID3DInclude,
    },
    core::PCSTR,
};

use crate::directx_renderer::shader_resources::{ShaderModule, ShaderStage};

const SOURCE: &str = include_str!(concat!(env!("OUT_DIR"), "/rounded_clip_shaders.hlsl"));
type ShaderCache = OnceLock<Result<Vec<u8>>>;
static SHADERS: [[ShaderCache; 2]; 8] = [const { [const { OnceLock::new() }; 2] }; 8];

pub(crate) fn shader_bytes(module: ShaderModule, stage: ShaderStage) -> Result<&'static [u8]> {
    SHADERS[module as usize][stage as usize]
        .get_or_init(|| {
            let (suffix, profile) = match stage {
                ShaderStage::Vertex => ("vertex", c"vs_4_1"),
                ShaderStage::Fragment => ("fragment", c"ps_4_1"),
            };
            let entry = CString::new(format!("{}_{suffix}", shader_name(module)))?;
            compile(&entry, profile)
        })
        .as_ref()
        .map(Vec::as_slice)
        .map_err(|error| anyhow::anyhow!("{error:#}"))
}

fn shader_name(module: ShaderModule) -> &'static str {
    match module {
        ShaderModule::Quad => "quad",
        ShaderModule::OpaqueQuad => "opaque_quad",
        ShaderModule::Shadow => "shadow",
        ShaderModule::Underline => "underline",
        ShaderModule::PathTile => "path_tile",
        ShaderModule::MonochromeSprite => "monochrome_sprite",
        ShaderModule::SubpixelSprite => "subpixel_sprite",
        ShaderModule::PolychromeSprite => "polychrome_sprite",
    }
}

fn compile(entry: &CStr, profile: &CStr) -> Result<Vec<u8>> {
    let mut code = None;
    let mut diagnostics = None;
    // SAFETY: SOURCE carries its length; entry and profile are NUL-terminated.
    // The staged HLSL is self-contained and needs no file include handler.
    unsafe {
        D3DCompile(
            SOURCE.as_ptr().cast(),
            SOURCE.len(),
            PCSTR::null(),
            None,
            None::<&ID3DInclude>,
            PCSTR(entry.as_ptr().cast()),
            PCSTR(profile.as_ptr().cast()),
            D3DCOMPILE_OPTIMIZATION_LEVEL3,
            0,
            &mut code,
            Some(&mut diagnostics),
        )
    }
    .with_context(|| {
        let diagnostics = diagnostics.as_ref().map(blob_bytes).unwrap_or_default();
        let message = String::from_utf8_lossy(diagnostics);
        format!(
            "compiling {}: {}",
            entry.to_string_lossy(),
            message.trim_end_matches('\0')
        )
    })?;
    let code = code.context("D3DCompile returned no shader bytecode")?;
    Ok(blob_bytes(&code).to_vec())
}

fn blob_bytes(blob: &ID3DBlob) -> &[u8] {
    // SAFETY: The blob owns the buffer for the duration of this borrow.
    unsafe {
        let len = blob.GetBufferSize();
        if len == 0 {
            return &[];
        }
        slice::from_raw_parts(blob.GetBufferPointer().cast(), len)
    }
}

#[cfg(test)]
mod tests {
    use super::{ShaderModule, ShaderStage, shader_bytes};

    #[test]
    fn embedded_polychrome_fragment_compiles_to_dxbc() {
        let bytes = shader_bytes(ShaderModule::PolychromeSprite, ShaderStage::Fragment)
            .expect("compile the embedded HLSL without source files");
        assert!(bytes.starts_with(b"DXBC"));
    }
}
