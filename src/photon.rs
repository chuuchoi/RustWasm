use wasm_bindgen::prelude::*;
use photon_rs::filters::filter;
use photon_rs::PhotonImage;

#[wasm_bindgen]
pub fn apply_ocean_filter(mut photon_img: PhotonImage) -> PhotonImage {
    // "oceanic" 필터 적용
    filter(&mut photon_img, "oceanic");
    
    // 필터링된 이미지 반환
    photon_img
}