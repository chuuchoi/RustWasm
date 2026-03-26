use wasm_bindgen::prelude::*;
pub mod wasm;
pub mod photon;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub fn add(left: u64, right: u64) -> u64 {
    let n = 123;
    return left + right + n;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
