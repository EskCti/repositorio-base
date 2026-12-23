//! Dispara o download do PDF no browser a partir do base64 recebido da API.

use crate::features::pdf::domain::PdfDownload;

/// No browser (wasm), decodifica base64 em `Blob` e aciona um `<a download>`.
/// No SSR/nativo retorna `false` (download é uma ação exclusiva do browser).
#[cfg(target_arch = "wasm32")]
pub fn trigger_download(download: &PdfDownload) -> bool {
    use base64::Engine;
    use wasm_bindgen::JsCast;

    let Ok(bytes) =
        base64::engine::general_purpose::STANDARD.decode(download.bytes_base64.as_bytes())
    else {
        return false;
    };
    let uint8 = js_sys::Uint8Array::new_from_slice(&bytes);
    let parts = js_sys::Array::new();
    parts.push(&uint8);
    let parts_value: wasm_bindgen::JsValue = parts.into();

    let options = web_sys::BlobPropertyBag::new();
    options.set_type(if download.content_type.is_empty() {
        "application/pdf"
    } else {
        &download.content_type
    });
    let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts_value, &options)
    else {
        return false;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return false;
    };
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        let _ = web_sys::Url::revoke_object_url(&url);
        return false;
    };
    let Ok(element) = document.create_element("a") else {
        let _ = web_sys::Url::revoke_object_url(&url);
        return false;
    };
    let Ok(anchor) = element.dyn_into::<web_sys::HtmlAnchorElement>() else {
        let _ = web_sys::Url::revoke_object_url(&url);
        return false;
    };
    anchor.set_href(&url);
    anchor.set_download(&download.filename);
    anchor.click();
    let _ = web_sys::Url::revoke_object_url(&url);
    true
}

#[cfg(not(target_arch = "wasm32"))]
pub fn trigger_download(_download: &PdfDownload) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_download_is_a_safe_noop() {
        let download = PdfDownload {
            filename: "report.pdf".into(),
            content_type: "application/pdf".into(),
            bytes_base64: "JVBERi0=".into(),
        };
        assert!(!trigger_download(&download));
    }
}
