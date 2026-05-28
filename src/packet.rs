//! `Packet` — a single encoded H.264 NAL unit / Annex-B byte stream
//! returned from `Encoder::next_packet`. Lifetime is bounded by the
//! encoder context that produced it.

/// One encoded packet from `Encoder::next_packet`.
pub struct Packet {
    /// Encoded byte data — Annex-B start codes included for direct
    /// hand-off to RTP packetizers or file recorders.
    data: Vec<u8>,
    /// Presentation timestamp in microseconds, same value passed to
    /// `Encoder::encode_nv12`.
    pub pts_us: i64,
    /// True if this packet starts an IDR (keyframe). The wire bit comes
    /// from scanning the first NAL type (nal_unit_type == 5).
    pub is_keyframe: bool,
}

impl Packet {
    /// Construct internally by the encoder. Public so external consumers
    /// can fabricate Packets in tests.
    pub fn new(data: Vec<u8>, pts_us: i64, is_keyframe: bool) -> Self {
        Self { data, pts_us, is_keyframe }
    }

    /// Borrow the encoded bytes. Lifetime tied to `self`.
    pub fn as_slice(&self) -> &[u8] {
        &self.data
    }

    /// Consume the packet, returning the owned byte vector.
    pub fn into_vec(self) -> Vec<u8> {
        self.data
    }
}
