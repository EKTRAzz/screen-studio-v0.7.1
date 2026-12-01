//! Advanced recording policy and bounded encoded-packet retention.
//! The replay queue is an engine building block, not a live replay implementation.
use crate::{media::{Codec, ColorMode, Container, EncodedPacket, StreamId}, Result, StudioError};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoOptions { pub codec: Codec, pub fps: u32, pub bitrate_bps: u32 }
impl VideoOptions {
    pub fn from_ui(codec: i32, fps: i32, mbps: i32) -> Result<Self> {
        let codec = match codec { 0 => Codec::H264, 1 => Codec::Hevc, _ => return Err(StudioError::InvalidConfig("unsupported codec selection")) };
        let fps = match fps { 0 => 30, 1 => 60, 2 => 120, _ => return Err(StudioError::InvalidConfig("unsupported FPS selection")) };
        if !(1..=200).contains(&mbps) { return Err(StudioError::InvalidConfig("bitrate must be 1–200 Mbps")); }
        Ok(Self { codec, fps, bitrate_bps: mbps as u32 * 1_000_000 })
    }
}
pub fn validate_native(codec: Codec, color: ColorMode, container: Container, lossless: bool) -> Result<()> {
    if color != ColorMode::Sdr8 { return Err(StudioError::BackendUnavailable("10-bit HDR pipeline")); }
    if codec == Codec::Av1 { return Err(StudioError::BackendUnavailable("AV1 encoder")); }
    if lossless { return Err(StudioError::BackendUnavailable("lossless encoder")); }
    if container != Container::Mp4 { return Err(StudioError::BackendUnavailable("native non-MP4 muxer")); }
    Ok(())
}

/// Accept packets in nondecreasing decode time (DTS, or PTS if no DTS).
/// Retain only complete GOP starts. If a GOP exceeds the budget, discard it
/// and wait for another video keyframe. A consumer must also retain codec
/// initialization data and rewrite timestamps when creating a replay file.
pub struct ReplayBuffer {
    packets: VecDeque<EncodedPacket>, max_bytes: usize, max_ns: u64,
    bytes: usize, last_time: Option<u64>,
}
fn time(p: &EncodedPacket) -> u64 { p.dts.unwrap_or(p.pts).0 }
fn key(p: &EncodedPacket) -> bool { p.stream == StreamId::Video && p.keyframe }
impl ReplayBuffer {
    pub fn new(max_bytes: usize, max_ns: u64) -> Result<Self> {
        if max_bytes == 0 || max_ns == 0 { return Err(StudioError::InvalidConfig("positive replay limits required")); }
        Ok(Self { packets: VecDeque::new(), max_bytes, max_ns, bytes: 0, last_time: None })
    }
    pub fn bytes(&self) -> usize { self.bytes }
    pub fn packets(&self) -> impl Iterator<Item=&EncodedPacket> { self.packets.iter() }
    pub fn clear(&mut self) { self.packets.clear(); self.bytes = 0; self.last_time = None; }
    pub fn push(&mut self, packet: EncodedPacket) -> Result<()> {
        let t = time(&packet);
        if self.last_time.is_some_and(|prev| t < prev) { return Err(StudioError::InvalidConfig("replay decode times must be ordered")); }
        self.last_time = Some(t);
        // Account for payload capacity and basic packet allocation overhead.
        let size = packet.data.capacity().saturating_add(std::mem::size_of::<EncodedPacket>());
        if size > self.max_bytes { self.packets.clear(); self.bytes = 0; return Ok(()); }
        if self.packets.is_empty() && !key(&packet) { return Ok(()); }
        if self.bytes.checked_add(size).is_none() { self.packets.clear(); self.bytes = 0; return Ok(()); }
        self.bytes += size;
        self.packets.push_back(packet);
        while self.bytes > self.max_bytes || self.packets.front().is_some_and(|p| t.saturating_sub(time(p)) > self.max_ns) {
            if let Some(p) = self.packets.pop_front() { self.bytes -= p.data.capacity() + std::mem::size_of::<EncodedPacket>(); }
            while self.packets.front().is_some_and(|p| !key(p)) {
                let p = self.packets.pop_front().unwrap(); self.bytes -= p.data.capacity() + std::mem::size_of::<EncodedPacket>();
            }
        }
        Ok(())
    }
}
