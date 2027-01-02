use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn has_documentation() {
    assert!(
        web_sys::window()
            .expect("No web window")
            .document()
            .is_some(),
        "No web document"
    );
}
