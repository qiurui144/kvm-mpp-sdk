# kvm-mpp

Safe Rust wrapper around Rockchip MPP for H.264 / H.265 hardware encode on RK3588.

Rockchip's `librockchip_mpp.so` ships as C ABI. This crate wraps it with:

- RAII `Encoder` / `Frame` / `Packet` types (no manual ref-counting)
- Strongly-typed `EncoderConfig` (no opaque `MppEncCfg` blobs)
- `Result<T, MppError>` instead of `i32` return codes
- Zero-copy `Frame::from_dmabuf_fd` for V4L2 → MPP pipelines

Extracted from [KVM main repo](https://github.com/qiurui144/KVM) `src/video/mpp_encoder.cpp` so Rust callers don't need to vendor KVM-specific C wrappers.

## Quick start

```rust
use kvm_mpp::{Encoder, EncoderConfig, Profile};

let cfg = EncoderConfig {
    width: 1920, height: 1080, fps: 60,
    bitrate_bps: 8_000_000, gop_size: 60,
    profile: Profile::High,
};
let mut enc = Encoder::new(&cfg)?;

let nv12 = capture_frame();  // 1920 * 1080 * 3 / 2 bytes
enc.encode_nv12(&nv12, /*pts_us=*/ 0)?;

while let Some(packet) = enc.next_packet()? {
    send_rtp(packet.as_slice(), packet.pts_us, packet.is_keyframe);
}
```

## API surface

| Type | Role |
|---|---|
| `Encoder` | Owns MPP context. Drop closes the encoder. |
| `EncoderConfig` | Width / height / fps / bitrate / GOP / profile. Validated. |
| `Profile` | `Baseline (66)` / `Main (77)` / `High (100)`. |
| `Packet` | Encoded Annex-B byte stream + pts_us + is_keyframe. |
| `MppError` | Typed error variants: `CreateFailed` / `InvalidConfig` / `EncodeFailed` / `BufferAllocFailed` / `FrameSizeMismatch` / `Raw`. |

## Build environment

- Target: `aarch64-unknown-linux-gnu` on RK3588 + friendly-elec BSP
- Dep: `librockchip_mpp.so` (from `rockchip-mpp-dev` Debian package)
- Non-aarch64 builds compile (for crate-level CI) but `Encoder::new` returns `CreateFailed(-1)` so unit tests don't need real hardware

## Status

- v0.1.0 — type-safe API surface + FFI stubs + EncoderConfig validation (this release)
- v0.2.0 — wire real `mpp_create` / `mpp_init` / `encode_put_frame` / `encode_get_packet` for aarch64
- v0.3.0 — dmabuf zero-copy `Frame::from_dmabuf_fd` (parallel to KVM Lever #1)
- v0.4.0 — H.265 + JPEG snapshot helpers

## License

Apache-2.0
