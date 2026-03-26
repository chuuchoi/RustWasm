<https://chuuchoi.github.io/RustWasm/>

# 🌊 Rust + WebAssembly Image Filter Engine

> Study project: First Rust & Wasm experience with photon_rs

<p align="center">
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/WebAssembly-654FF0?style=for-the-badge&logo=webassembly&logoColor=white" alt="Wasm">
  <img src="https://img.shields.io/badge/photon_rs-FF6B6B?style=for-the-badge" alt="photon_rs">
</p>

## 🎯 Overview

Rust와 WebAssembly를 처음 사용해보는 Study 프로젝트입니다. `photon_rs` 라이브러리를 활용하여 웹 브라우저에서 이미지에 다양한 필터를 적용할 수 있는 이미지 필터링 엔진을 구현했습니다.

현재 **Ocean 필터 (oceanic)**가 적용되어 있으며, 브라우저에서 직접 이미지를 업로드하여 테스트할 수 있습니다.

## 🛠️ Tech Stack

| Category | Technology |
|----------|-------------|
| Language | **Rust** |
| Wasm Runtime | **WebAssembly (wasm-bindgen)** |
| Image Processing | **photon_rs** |
| Serialization | **serde**, **serde-wasm-bindgen** |
| Build Target | `wasm32-unknown-unknown` |

## 📦 Dependencies

```toml
[dependencies]
photon-rs = "0.3.2"
wasm-bindgen = "0.2.114"
serde = { version = "1.0.228", features = ["derive"] }
serde-wasm-bindgen = "0.6.5"
serde_json = "1.0.149"
console_error_panic_hook = "0.1.7"
```

## 🚀 Quick Start

### 1. Build WASM

```bash
# Rust nightly & wasm-pack 설치가 필요합니다
rustup target add wasm32-unknown-unknown
cargo install wasm-pack

# 빌드
wasm-pack build --target web
```

### 2. Run Dev Server

```bash
# 간단한 HTTP 서버로 index.html 열기
python -m http.server 8080
# 또는
npx serve .
```

브라우저에서 `http://localhost:8080` 접근 후 이미지를 업로드하면 Ocean 필터가 적용됩니다.

## 💻 Usage

### JavaScript에서 사용하기

```javascript
import init, { apply_ocean_filter, PhotonImage } from './pkg/rs_wasm.js';

await init();

// HTML Image → PhotonImage 변환
let p_img = PhotonImage.new_from_image(imgElement);

// Rust에서 Ocean 필터 적용
let result_img = apply_ocean_filter(p_img);

// 결과 이미지 데이터 가져오기
const imageData = result_img.get_image_data();
ctx.putImageData(imageData, 0, 0);

// 메모리 해제
result_img.free();
```

### JSON Processing (Rust ↔ JavaScript)

```javascript
// Rust에서 JSON 파싱 후 age + 1
process_json('{"name":"chuuchoi","age":30}')
// Result: {"name":"chuuchoi","age":31}

// JsValue 직렬화
prc({name: "chuuchoi", age: 30})
// Result: {name: "hello, chuuchoi", age: 32}
```

## 📁 Project Structure

```
rs-wasm/
├── src/
│   ├── lib.rs        # 메인 라이브러리 + panic hook
│   ├── photon.rs     # Ocean 필터 구현
│   ├── wasm.rs       # JSON 처리 함수
│   └── main.rs       # Binary 타겟 (abc 모듈 테스트)
├── index.html        # 데모 페이지
├── Cargo.toml        # Rust 의존성
└── pkg/              # wasm-pack 빌드 출력
```

## 🔧 Available Filters

현재 구현된 필터:

| Filter Name | Description |
|-------------|-------------|
| `oceanic` | 푸른빛 오션 필터 |

photon_rs는 30+ 이상의 내장 필터를 제공합니다:
- `sunset`, `solarize`, `sharpen`, `blur`
- `hue_rotate`, `grayscale`, `sepia`
- `oceanic`, `hermes`, `fire`, `twilight` ...

**추가 필터 적용 방법** (`src/photon.rs`):

```rust
use photon_rs::filters::filter;

#[wasm_bindgen]
pub fn apply_custom_filter(mut photon_img: PhotonImage) -> PhotonImage {
    filter(&mut photon_img, "sunset");  // 필터 이름만 변경
    photon_img
}
```

## 🎓 Learning Points

이 프로젝트를 통해 학습한 내용:

1. **Rust → Wasm 컴파일** - `wasm-bindgen`으로 JS와 Rust 연결
2. **photon_rs 라이브러리** - 이미지 필터링 기본
3. **serde를 통한 직렬화** - Rust ↔ JavaScript 데이터 교환
4. **Canvas API 연동** - 브라우저에서 이미지 처리 결과 렌더링
5. **Wasm 메모리 관리** - `free()`를 통한 메모리 해제

npm i @silvia-odwyer/photon
실무적인 관점에서는 이미 잘 만들어진 npm 패키지를 쓰는 게 훨씬 효율적입니다. 굳이 직접 빌드하지 않아도 되는 이유는 다음과 같습니다.
# 관리의 편의성
복잡한 설정 생략: Rust 설치, wasm-pack 빌드 환경 구축, Cargo.toml 의존성 관리 등을 신경 쓸 필요가 없습니다.
업데이트: 라이브러리에 버그가 수정되거나 성능이 개선되면 npm update 한 번으로 끝납니다.
# 검증된 안정성
@silvia-odwyer/photon 패키지는 이미 다양한 환경(Webpack, Rollup 등)에서의 호환성 테스트가 끝난 상태입니다. 직접 빌드할 때 겪을 수 있는 메모리 누수나 바인딩 에러를 줄일 수 있죠.

# **그럼에도 불구하고 "직접 빌드(WASM+Rust)"를 배우는 이유**
스터디 목적으로 해보신 과정은 다음과 같은 상황에서 강력한 무기가 됩니다.
1. 커스텀 로직 추가: photon에 없는 자신만의 고유한 이미지 처리 알고리즘(예: 특정 패턴 인식, 커스텀 암호화 등)을 넣고 싶을 때.
2. 최적화: 필요한 기능만 골라 담아 WASM 파일 용량을 최소화하고 싶을 때 (패키지 전체를 받으면 용량이 클 수 있음).
3. 성능 극대화: 여러 필터를 체이닝할 때 JS와 WASM 사이를 왔다 갔다 하는 비용(Copying overhead)을 줄이기 위해, 모든 연산을 Rust 내부에서 한 번에 처리하고 최종 결과만 JS로 보낼 때.