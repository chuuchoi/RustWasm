use wasm_bindgen::prelude::*;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
struct User {
    name: String,
    age: u32,
}

#[wasm_bindgen]
pub fn process_json(input: &str) -> String {
    // JSON → Rust struct
    let mut user: User = serde_json::from_str(input).unwrap();

    // 데이터 가공
    user.age += 1;

    // Rust struct → JSON
    serde_json::to_string(&user).unwrap()
}


#[wasm_bindgen]
pub fn prc(obj: JsValue) -> JsValue {
    let mut user: User = serde_wasm_bindgen::from_value(obj).unwrap();
    user.name = format!("hello, {}", user.name);
    user.age += 2;
    serde_wasm_bindgen::to_value(&user).unwrap()
}