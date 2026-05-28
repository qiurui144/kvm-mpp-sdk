//! kvm-mpp — Safe Rust wrapper around Rockchip MPP H.264/H.265 hardware encode.
//!
//! Rockchip's MPP (Media Process Platform) ships as `librockchip_mpp.so`
//! with a C ABI. This crate provides:
//!
//! - Safe RAII wrappers (`Encoder`, `Frame`, `Packet`)
//! - Strongly-typed encoder configuration (`EncoderConfig` instead of
//!   `MppEncCfg` opaque blob)
//! - `Result<T, MppError>` instead of negative return codes
//! - Zero-copy `Frame::from_dmabuf_fd` for V4L2 → MPP pipelines
//!
//! Extracted from [KVM main repo](https://github.com/qiurui144/KVM)
//! `src/video/mpp_encoder.cpp` so Rust callers don't need to vendor the
//! KVM-specific C wrapper.
//!
//! # Example
//!
//! ```no_run
//! use kvm_mpp::{Encoder, EncoderConfig, Profile};
//!
//! let cfg = EncoderConfig {
//!     width: 1920,
//!     height: 1080,
//!     fps: 60,
//!     bitrate_bps: 8_000_000,
//!     gop_size: 60,
//!     profile: Profile::High,
//! };
//! let mut enc = Encoder::new(&cfg)?;
//!
//! // feed NV12 frames in a loop
//! let nv12_buf = vec![0u8; (1920 * 1080 * 3 / 2) as usize];
//! enc.encode_nv12(&nv12_buf, /*pts_us=*/ 0)?;
//! while let Some(packet) = enc.next_packet()? {
//!     send_to_rtp_packetizer(packet.as_slice(), packet.pts_us, packet.is_keyframe);
//! }
//! # fn send_to_rtp_packetizer(_d: &[u8], _p: i64, _k: bool) {}
//! # Ok::<(), kvm_mpp::MppError>(())
//! ```

#![warn(missing_docs)]

pub mod error;
pub mod config;
pub mod encoder;
pub mod packet;

pub use config::{EncoderConfig, Profile};
pub use encoder::Encoder;
pub use error::MppError;
pub use packet::Packet;

/// Crate version. Set by Cargo at compile time.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
