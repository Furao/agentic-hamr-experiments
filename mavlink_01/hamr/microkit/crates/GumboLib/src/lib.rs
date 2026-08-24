#![cfg_attr(not(test), no_std)]

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]

#![allow(dead_code)]
#![allow(static_mut_refs)]
#![allow(unused_imports)]
#![allow(unused_macros)]
#![allow(unused_parens)]
#![allow(unused_unsafe)]
#![allow(unused_variables)]

#![feature(proc_macro_hygiene)]
#![cfg_attr(not(verus_keep_ghost), feature(stmt_expr_attributes))]

// This file will not be overwritten if HAMR codegen is rerun

use data::*;
use vstd::prelude::*;

macro_rules! implies {
  ($lhs: expr, $rhs: expr) => {
    !$lhs || $rhs
  };
}

macro_rules! impliesL {
  ($lhs: expr, $rhs: expr) => {
    !$lhs | $rhs
  };
}

// Developer implementation for the abstract RxFirewall split relation.  This
// lives outside the generated marker so HAMR code generation preserves it.
pub fn frame_matches_header_payload_pair__developer_gumbox(
  aframe: open_platform_Data_Model::RawEthernetMessage,
  pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  if pair.header_length != 42u16 || pair.payload_length > 1558u16 {
    return false;
  }
  for i in 0..42 {
    if aframe[i] != pair.header[i] {
      return false;
    }
  }
  for i in 0..1558 {
    if aframe[i + 42] != pair.payload[i] {
      return false;
    }
  }
  true
}

// Reconstruction is the converse use of the same byte-for-byte relation.
pub fn header_payload_pair_reconstructs_frame__developer_gumbox(
  pair: open_platform_Data_Model::HeaderPayloadPair,
  aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  frame_matches_header_payload_pair__developer_gumbox(aframe, pair)
}

// BEGIN MARKER GUMBO RUST MARKER
pub fn TCP_ALLOWED_PORTS() -> open_platform_Data_Model::u16Array
{
  [5760u16]
}

pub fn UDP_ALLOWED_PORTS() -> open_platform_Data_Model::u16Array
{
  [68u16]
}

pub fn two_bytes_to_u16_le(
  byte0: u8,
  byte1: u8) -> u16
{
  ((byte1) as u16) * 256u16 + ((byte0) as u16)
}

pub fn two_bytes_to_u16_be(
  byte0: u8,
  byte1: u8) -> u16
{
  ((byte0) as u16) * 256u16 + ((byte1) as u16)
}

pub fn three_bytes_to_u32(
  byte0: u8,
  byte1: u8,
  byte2: u8) -> u32
{
  ((byte2) as u32) * 65536u32 + ((byte1) as u32) * 256u32 + ((byte0) as u32)
}

pub fn frame_is_wellformed_eth2(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  valid_frame_ethertype(aframe) && valid_frame_dst_addr(aframe)
}

pub fn valid_frame_ethertype(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  frame_has_ipv4(aframe) | frame_has_arp(aframe) |
    frame_has_ipv6(aframe)
}

pub fn valid_frame_dst_addr(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    !((aframe[0] == 0u8) &&
      (aframe[1] == 0u8) &&
      (aframe[2] == 0u8) &&
      (aframe[3] == 0u8) &&
      (aframe[4] == 0u8) &&
      (aframe[5] == 0u8))
}

pub fn frame_has_ipv4(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    ((aframe[12] == 8u8) &&
      (aframe[13] == 0u8))
}

pub fn frame_has_ipv6(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    ((aframe[12] == 134u8) &&
      (aframe[13] == 221u8))
}

pub fn frame_has_arp(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    ((aframe[12] == 8u8) &&
      (aframe[13] == 6u8))
}

pub fn arp_has_ipv4(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    ((aframe[16] == 8u8) &&
      (aframe[17] == 0u8))
}

pub fn arp_has_ipv6(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    ((aframe[16] == 134u8) &&
      (aframe[17] == 221u8))
}

pub fn valid_arp_ptype(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  arp_has_ipv4(aframe) | arp_has_ipv6(aframe)
}

pub fn valid_arp_op(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    ((aframe[20] == 0u8) &&
      (aframe[21] == 1u8) |
        (aframe[21] == 2u8))
}

pub fn valid_arp_htype(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    ((aframe[14] == 0u8) &&
      (aframe[15] == 1u8))
}

pub fn wellformed_arp_frame(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  valid_arp_op(aframe) && valid_arp_htype(aframe) &&
    valid_arp_ptype(aframe)
}

pub fn valid_ipv4_length(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    (two_bytes_to_u16_be(aframe[16], aframe[17]) >= 20u16) &&
    (two_bytes_to_u16_be(aframe[16], aframe[17]) <= 1586u16)
}

pub fn valid_ipv4_protocol(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    (aframe[23] == 0u8) |
      (aframe[23] == 1u8) |
      (aframe[23] == 2u8) |
      (aframe[23] == 6u8) |
      (aframe[23] == 17u8) |
      (aframe[23] == 43u8) |
      (aframe[23] == 44u8) |
      (aframe[23] == 58u8) |
      (aframe[23] == 59u8) |
      (aframe[23] == 60u8)
}

pub fn valid_ipv4_vers_ihl(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    (aframe[14] == 69u8)
}

pub fn wellformed_ipv4_frame(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  valid_ipv4_protocol(aframe) && valid_ipv4_length(aframe) &&
    valid_ipv4_vers_ihl(aframe)
}

pub fn valid_ipv6(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  frame_is_wellformed_eth2(aframe) && frame_has_ipv6(aframe)
}

pub fn valid_arp(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  frame_is_wellformed_eth2(aframe) && frame_has_arp(aframe) &&
    wellformed_arp_frame(aframe)
}

pub fn valid_ipv4(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  frame_is_wellformed_eth2(aframe) && frame_has_ipv4(aframe) &&
    wellformed_ipv4_frame(aframe)
}

pub fn ipv4_length(aframe: open_platform_Data_Model::RawEthernetMessage) -> u16
{
  two_bytes_to_u16_le(aframe[16], aframe[17])
}

pub fn valid_output_arp_size(output: open_platform_Data_Model::SizedEthernetMessage_Impl) -> bool
{
  output.sz == 64u16
}

pub fn valid_output_ipv4_size(
  input: open_platform_Data_Model::RawEthernetMessage,
  output: open_platform_Data_Model::SizedEthernetMessage_Impl) -> bool
{
  (input.len() == 1600) &&
    (output.sz == two_bytes_to_u16_be(input[16], input[17]) + 14u16)
}

pub fn tx_allow_outbound_frame(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  valid_arp(aframe) | valid_ipv4(aframe)
}

pub fn ipv4_is_tcp(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    (aframe[23] == 6u8)
}

pub fn ipv4_is_udp(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    (aframe[23] == 17u8)
}

pub fn tcp_is_valid_port(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    (two_bytes_to_u16_be(aframe[36], aframe[37]) == TCP_ALLOWED_PORTS()[0])
}

pub fn udp_is_valid_port(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    (two_bytes_to_u16_be(aframe[36], aframe[37]) == UDP_ALLOWED_PORTS()[0])
}

pub fn frame_has_ipv4_tcp_on_allowed_port_quant(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    (0..=TCP_ALLOWED_PORTS().len() - 1).any(|i| TCP_ALLOWED_PORTS()[i] == two_bytes_to_u16_be(aframe[36], aframe[37]))
}

pub fn udp_is_valid_dst_port(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    (0..=UDP_ALLOWED_PORTS().len() - 1).any(|i| UDP_ALLOWED_PORTS()[i] == two_bytes_to_u16_be(aframe[36], aframe[37]))
}

pub fn valid_ipv4_tcp(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  frame_is_wellformed_eth2(aframe) && frame_has_ipv4(aframe) &&
    wellformed_ipv4_frame(aframe) &&
    ipv4_is_tcp(aframe)
}

pub fn udp_length_has_header(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    (two_bytes_to_u16_be(aframe[38], aframe[39]) >= 8u16)
}

pub fn udp_length_matches_ipv4(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  (aframe.len() == 1600) &&
    (two_bytes_to_u16_be(aframe[38], aframe[39]) == two_bytes_to_u16_be(aframe[16], aframe[17]) - 20u16)
}

pub fn wellformed_udp_segment(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  udp_length_has_header(aframe) && udp_length_matches_ipv4(aframe)
}

pub fn valid_ipv4_udp(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  frame_is_wellformed_eth2(aframe) && frame_has_ipv4(aframe) &&
    wellformed_ipv4_frame(aframe) &&
    ipv4_is_udp(aframe) &&
    wellformed_udp_segment(aframe)
}

pub fn valid_ipv4_tcp_port(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  valid_ipv4_tcp(aframe) && frame_has_ipv4_tcp_on_allowed_port_quant(aframe)
}

pub fn valid_ipv4_udp_port(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  valid_ipv4_udp(aframe) && udp_is_valid_dst_port(aframe)
}

pub fn udp_source_port(aframe: open_platform_Data_Model::RawEthernetMessage) -> u16
{
  two_bytes_to_u16_be(aframe[34], aframe[35])
}

pub fn udp_destination_port(aframe: open_platform_Data_Model::RawEthernetMessage) -> u16
{
  two_bytes_to_u16_be(aframe[36], aframe[37])
}

pub fn rx_route_to_mavlink(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  valid_ipv4_udp(aframe) &&
    (udp_source_port(aframe) == 14550u16) &&
    (udp_destination_port(aframe) == 14562u16)
}

pub fn rx_direct_udp_allowed(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  valid_ipv4_udp_port(aframe) &&
    (udp_source_port(aframe) != 14550u16) &&
    (udp_destination_port(aframe) != 14562u16)
}

pub fn rx_direct_allowed(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  valid_arp(aframe) || rx_direct_udp_allowed(aframe)
}

pub fn valid_header_payload_pair(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  (pair.header_length == 42u16) &&
    (pair.payload_length <= 1558u16)
}

pub fn valid_ipv4_udp_header_payload_pair(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  valid_header_payload_pair(pair) && !((pair.header[0] == 0u8) &&
    (pair.header[1] == 0u8) &&
    (pair.header[2] == 0u8) &&
    (pair.header[3] == 0u8) &&
    (pair.header[4] == 0u8) &&
    (pair.header[5] == 0u8)) &&
    (pair.header[12] == 8u8) &&
    (pair.header[13] == 0u8) &&
    (pair.header[14] == 69u8) &&
    (pair.header[23] == 17u8) &&
    (two_bytes_to_u16_be(pair.header[16], pair.header[17]) >= 28u16) &&
    (two_bytes_to_u16_be(pair.header[16], pair.header[17]) <= 1586u16) &&
    (two_bytes_to_u16_be(pair.header[38], pair.header[39]) >= 8u16) &&
    (two_bytes_to_u16_be(pair.header[38], pair.header[39]) == two_bytes_to_u16_be(pair.header[16], pair.header[17]) - 20u16) &&
    (two_bytes_to_u16_be(pair.header[38], pair.header[39]) == pair.payload_length + 8u16)
}

/// GUMBOX wrapper for the GUMBO spec function `test` that delegates to the developer-supplied GUMBOX
/// specification function that must have the following signature:
/// 
///   pub exec fn frame_matches_header_payload_pair__developer_gumbox(
///         aframe: open_platform_Data_Model::RawEthernetMessage,
///         pair: open_platform_Data_Model::HeaderPayloadPair) -> (res: bool) { ... }
/// 
/// The semantics of the GUMBO spec function are entirely defined by the developer-supplied implementation.
pub fn frame_matches_header_payload_pair(
  aframe: open_platform_Data_Model::RawEthernetMessage,
  pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  frame_matches_header_payload_pair__developer_gumbox(aframe, pair)
}

pub fn mavlink_is_v1(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  pair.payload[0] == 254u8
}

pub fn mavlink_is_v2(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  pair.payload[0] == 253u8
}

pub fn mavlink_v1_length_matches(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  pair.payload_length == two_bytes_to_u16_le(pair.payload[1], 0u8) + 8u16
}

pub fn mavlink_v2_unsigned_length_matches(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  (pair.payload[2] == 0u8) &&
    (pair.payload_length == two_bytes_to_u16_le(pair.payload[1], 0u8) + 12u16)
}

pub fn mavlink_v2_signed_length_matches(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  (pair.payload[2] == 1u8) &&
    (pair.payload_length == two_bytes_to_u16_le(pair.payload[1], 0u8) + 25u16)
}

pub fn mavlink_v2_length_matches(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  mavlink_v2_unsigned_length_matches(pair) || mavlink_v2_signed_length_matches(pair)
}

pub fn mavlink_v1_message_id(pair: open_platform_Data_Model::HeaderPayloadPair) -> u32
{
  three_bytes_to_u32(pair.payload[5], 0u8, 0u8)
}

pub fn mavlink_v2_message_id(pair: open_platform_Data_Model::HeaderPayloadPair) -> u32
{
  three_bytes_to_u32(pair.payload[7], pair.payload[8], pair.payload[9])
}

pub fn mavlink_command_field_present(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  (implies!(
    mavlink_is_v1(pair) &&
      (mavlink_v1_message_id(pair) == 75u32),
    (pair.payload_length >= 35u16))) &&
    (implies!(
      mavlink_is_v1(pair) &&
        (mavlink_v1_message_id(pair) == 76u32),
      (pair.payload_length >= 36u16))) &&
    (implies!(
      mavlink_is_v2(pair) &&
        (mavlink_v2_message_id(pair) == 75u32),
      (pair.payload_length >= 39u16))) &&
    (implies!(
      mavlink_is_v2(pair) &&
        (mavlink_v2_message_id(pair) == 76u32),
      (pair.payload_length >= 40u16)))
}

pub fn mavlink_wellformed(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  valid_ipv4_udp_header_payload_pair(pair) &&
    ((mavlink_is_v1(pair) &&
      (pair.payload_length >= 8u16) &&
      mavlink_v1_length_matches(pair) ||
      mavlink_is_v2(pair) &&
        (pair.payload_length >= 12u16) &&
        mavlink_v2_length_matches(pair)) &&
      mavlink_command_field_present(pair))
}

pub fn mavlink_v1_command_int_is_flash_bootloader(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  mavlink_is_v1(pair) &&
    (mavlink_v1_message_id(pair) == 75u32) &&
    (two_bytes_to_u16_le(pair.payload[33], pair.payload[34]) == 42650u16)
}

pub fn mavlink_v1_command_long_is_flash_bootloader(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  mavlink_is_v1(pair) &&
    (mavlink_v1_message_id(pair) == 76u32) &&
    (two_bytes_to_u16_le(pair.payload[34], pair.payload[35]) == 42650u16)
}

pub fn mavlink_v2_command_int_is_flash_bootloader(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  mavlink_is_v2(pair) &&
    (mavlink_v2_message_id(pair) == 75u32) &&
    (two_bytes_to_u16_le(pair.payload[37], pair.payload[38]) == 42650u16)
}

pub fn mavlink_v2_command_long_is_flash_bootloader(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  mavlink_is_v2(pair) &&
    (mavlink_v2_message_id(pair) == 76u32) &&
    (two_bytes_to_u16_le(pair.payload[38], pair.payload[39]) == 42650u16)
}

pub fn mavlink_is_flash_bootloader_command(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  mavlink_wellformed(pair) &&
    (mavlink_v1_command_int_is_flash_bootloader(pair) || mavlink_v1_command_long_is_flash_bootloader(pair) ||
      mavlink_v2_command_int_is_flash_bootloader(pair) ||
      mavlink_v2_command_long_is_flash_bootloader(pair))
}

pub fn mavlink_allowed(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
{
  mavlink_wellformed(pair) && !(mavlink_is_flash_bootloader_command(pair))
}

/// GUMBOX wrapper for the GUMBO spec function `test` that delegates to the developer-supplied GUMBOX
/// specification function that must have the following signature:
/// 
///   pub exec fn header_payload_pair_reconstructs_frame__developer_gumbox(
///         pair: open_platform_Data_Model::HeaderPayloadPair,
///         aframe: open_platform_Data_Model::RawEthernetMessage) -> (res: bool) { ... }
/// 
/// The semantics of the GUMBO spec function are entirely defined by the developer-supplied implementation.
pub fn header_payload_pair_reconstructs_frame(
  pair: open_platform_Data_Model::HeaderPayloadPair,
  aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  header_payload_pair_reconstructs_frame__developer_gumbox(pair, aframe)
}

pub fn rx_allow_outbound_frame(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
{
  rx_direct_allowed(aframe) || rx_route_to_mavlink(aframe)
}
// END MARKER GUMBO RUST MARKER

verus! {

  // BEGIN MARKER GUMBO VERUS MARKER
  pub open spec fn TCP_ALLOWED_PORTS_spec() -> open_platform_Data_Model::u16Array
  {
    [5760u16]
  }

  pub open spec fn UDP_ALLOWED_PORTS_spec() -> open_platform_Data_Model::u16Array
  {
    [68u16]
  }

  pub open spec fn two_bytes_to_u16_le_spec(
    byte0: u8,
    byte1: u8) -> u16
  {
    (((byte1) as u16) * 256u16 + ((byte0) as u16)) as u16
  }

  pub open spec fn two_bytes_to_u16_be_spec(
    byte0: u8,
    byte1: u8) -> u16
  {
    (((byte0) as u16) * 256u16 + ((byte1) as u16)) as u16
  }

  pub open spec fn three_bytes_to_u32_spec(
    byte0: u8,
    byte1: u8,
    byte2: u8) -> u32
  {
    (((byte2) as u32) * 65536u32 + ((byte1) as u32) * 256u32 + ((byte0) as u32)) as u32
  }

  pub open spec fn frame_is_wellformed_eth2_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    valid_frame_ethertype_spec(aframe) && valid_frame_dst_addr_spec(aframe)
  }

  pub open spec fn valid_frame_ethertype_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (frame_has_ipv4_spec(aframe) || frame_has_arp_spec(aframe)) ||
      frame_has_ipv6_spec(aframe)
  }

  pub open spec fn valid_frame_dst_addr_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      !((aframe[0] == 0u8) &&
        (aframe[1] == 0u8) &&
        (aframe[2] == 0u8) &&
        (aframe[3] == 0u8) &&
        (aframe[4] == 0u8) &&
        (aframe[5] == 0u8))
  }

  pub open spec fn frame_has_ipv4_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      ((aframe[12] == 8u8) &&
        (aframe[13] == 0u8))
  }

  pub open spec fn frame_has_ipv6_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      ((aframe[12] == 134u8) &&
        (aframe[13] == 221u8))
  }

  pub open spec fn frame_has_arp_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      ((aframe[12] == 8u8) &&
        (aframe[13] == 6u8))
  }

  pub open spec fn arp_has_ipv4_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      ((aframe[16] == 8u8) &&
        (aframe[17] == 0u8))
  }

  pub open spec fn arp_has_ipv6_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      ((aframe[16] == 134u8) &&
        (aframe[17] == 221u8))
  }

  pub open spec fn valid_arp_ptype_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    arp_has_ipv4_spec(aframe) || arp_has_ipv6_spec(aframe)
  }

  pub open spec fn valid_arp_op_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      ((aframe[20] == 0u8) &&
        ((aframe[21] == 1u8) ||
          (aframe[21] == 2u8)))
  }

  pub open spec fn valid_arp_htype_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      ((aframe[14] == 0u8) &&
        (aframe[15] == 1u8))
  }

  pub open spec fn wellformed_arp_frame_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    valid_arp_op_spec(aframe) && valid_arp_htype_spec(aframe) &&
      valid_arp_ptype_spec(aframe)
  }

  pub open spec fn valid_ipv4_length_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      (two_bytes_to_u16_be_spec(aframe[16], aframe[17]) >= 20u16) &&
      (two_bytes_to_u16_be_spec(aframe[16], aframe[17]) <= 1586u16)
  }

  pub open spec fn valid_ipv4_protocol_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      ((((((((((aframe[23] == 0u8) ||
        (aframe[23] == 1u8)) ||
        (aframe[23] == 2u8)) ||
        (aframe[23] == 6u8)) ||
        (aframe[23] == 17u8)) ||
        (aframe[23] == 43u8)) ||
        (aframe[23] == 44u8)) ||
        (aframe[23] == 58u8)) ||
        (aframe[23] == 59u8)) ||
        (aframe[23] == 60u8))
  }

  pub open spec fn valid_ipv4_vers_ihl_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      (aframe[14] == 69u8)
  }

  pub open spec fn wellformed_ipv4_frame_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    valid_ipv4_protocol_spec(aframe) && valid_ipv4_length_spec(aframe) &&
      valid_ipv4_vers_ihl_spec(aframe)
  }

  pub open spec fn valid_ipv6_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    frame_is_wellformed_eth2_spec(aframe) && frame_has_ipv6_spec(aframe)
  }

  pub open spec fn valid_arp_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    frame_is_wellformed_eth2_spec(aframe) && frame_has_arp_spec(aframe) &&
      wellformed_arp_frame_spec(aframe)
  }

  pub open spec fn valid_ipv4_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    frame_is_wellformed_eth2_spec(aframe) && frame_has_ipv4_spec(aframe) &&
      wellformed_ipv4_frame_spec(aframe)
  }

  pub open spec fn ipv4_length_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> u16
  {
    two_bytes_to_u16_le_spec(aframe[16], aframe[17])
  }

  pub open spec fn valid_output_arp_size_spec(output: open_platform_Data_Model::SizedEthernetMessage_Impl) -> bool
  {
    output.sz == 64u16
  }

  pub open spec fn valid_output_ipv4_size_spec(
    input: open_platform_Data_Model::RawEthernetMessage,
    output: open_platform_Data_Model::SizedEthernetMessage_Impl) -> bool
  {
    (input.len() == 1600) &&
      (output.sz == two_bytes_to_u16_be_spec(input[16], input[17]) + 14u16)
  }

  pub open spec fn tx_allow_outbound_frame_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    valid_arp_spec(aframe) || valid_ipv4_spec(aframe)
  }

  pub open spec fn ipv4_is_tcp_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      (aframe[23] == 6u8)
  }

  pub open spec fn ipv4_is_udp_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      (aframe[23] == 17u8)
  }

  pub open spec fn tcp_is_valid_port_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      (two_bytes_to_u16_be_spec(aframe[36], aframe[37]) == TCP_ALLOWED_PORTS_spec()[0])
  }

  pub open spec fn udp_is_valid_port_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      (two_bytes_to_u16_be_spec(aframe[36], aframe[37]) == UDP_ALLOWED_PORTS_spec()[0])
  }

  pub open spec fn frame_has_ipv4_tcp_on_allowed_port_quant_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      exists|i:int| 0 <= i <= TCP_ALLOWED_PORTS_spec().len() - 1 && #[trigger] TCP_ALLOWED_PORTS_spec()[i] == two_bytes_to_u16_be_spec(aframe[36], aframe[37])
  }

  pub open spec fn udp_is_valid_dst_port_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      exists|i:int| 0 <= i <= UDP_ALLOWED_PORTS_spec().len() - 1 && #[trigger] UDP_ALLOWED_PORTS_spec()[i] == two_bytes_to_u16_be_spec(aframe[36], aframe[37])
  }

  pub open spec fn valid_ipv4_tcp_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    frame_is_wellformed_eth2_spec(aframe) && frame_has_ipv4_spec(aframe) &&
      wellformed_ipv4_frame_spec(aframe) &&
      ipv4_is_tcp_spec(aframe)
  }

  pub open spec fn udp_length_has_header_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      (two_bytes_to_u16_be_spec(aframe[38], aframe[39]) >= 8u16)
  }

  pub open spec fn udp_length_matches_ipv4_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    (aframe.len() == 1600) &&
      (two_bytes_to_u16_be_spec(aframe[38], aframe[39]) == two_bytes_to_u16_be_spec(aframe[16], aframe[17]) - 20u16)
  }

  pub open spec fn wellformed_udp_segment_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    udp_length_has_header_spec(aframe) && udp_length_matches_ipv4_spec(aframe)
  }

  pub open spec fn valid_ipv4_udp_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    frame_is_wellformed_eth2_spec(aframe) && frame_has_ipv4_spec(aframe) &&
      wellformed_ipv4_frame_spec(aframe) &&
      ipv4_is_udp_spec(aframe) &&
      wellformed_udp_segment_spec(aframe)
  }

  pub open spec fn valid_ipv4_tcp_port_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    valid_ipv4_tcp_spec(aframe) && frame_has_ipv4_tcp_on_allowed_port_quant_spec(aframe)
  }

  pub open spec fn valid_ipv4_udp_port_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    valid_ipv4_udp_spec(aframe) && udp_is_valid_dst_port_spec(aframe)
  }

  pub open spec fn udp_source_port_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> u16
  {
    two_bytes_to_u16_be_spec(aframe[34], aframe[35])
  }

  pub open spec fn udp_destination_port_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> u16
  {
    two_bytes_to_u16_be_spec(aframe[36], aframe[37])
  }

  pub open spec fn rx_route_to_mavlink_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    valid_ipv4_udp_spec(aframe) &&
      (udp_source_port_spec(aframe) == 14550u16) &&
      (udp_destination_port_spec(aframe) == 14562u16)
  }

  pub open spec fn rx_direct_udp_allowed_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    valid_ipv4_udp_port_spec(aframe) &&
      (udp_source_port_spec(aframe) != 14550u16) &&
      (udp_destination_port_spec(aframe) != 14562u16)
  }

  pub open spec fn rx_direct_allowed_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    valid_arp_spec(aframe) || rx_direct_udp_allowed_spec(aframe)
  }

  pub open spec fn valid_header_payload_pair_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    (pair.header_length == 42u16) &&
      (pair.payload_length <= 1558u16)
  }

  pub open spec fn valid_ipv4_udp_header_payload_pair_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    valid_header_payload_pair_spec(pair) && !((pair.header[0] == 0u8) &&
      (pair.header[1] == 0u8) &&
      (pair.header[2] == 0u8) &&
      (pair.header[3] == 0u8) &&
      (pair.header[4] == 0u8) &&
      (pair.header[5] == 0u8)) &&
      (pair.header[12] == 8u8) &&
      (pair.header[13] == 0u8) &&
      (pair.header[14] == 69u8) &&
      (pair.header[23] == 17u8) &&
      (two_bytes_to_u16_be_spec(pair.header[16], pair.header[17]) >= 28u16) &&
      (two_bytes_to_u16_be_spec(pair.header[16], pair.header[17]) <= 1586u16) &&
      (two_bytes_to_u16_be_spec(pair.header[38], pair.header[39]) >= 8u16) &&
      (two_bytes_to_u16_be_spec(pair.header[38], pair.header[39]) == two_bytes_to_u16_be_spec(pair.header[16], pair.header[17]) - 20u16) &&
      (two_bytes_to_u16_be_spec(pair.header[38], pair.header[39]) == pair.payload_length + 8u16)
  }

  /// Verus wrapper for the GUMBO spec function `test` that delegates to the developer-supplied Verus
  /// specification function that must have the following signature:
  /// 
  ///   pub open spec fn frame_matches_header_payload_pair__developer_verus(
  ///         aframe: open_platform_Data_Model::RawEthernetMessage,
  ///         pair: open_platform_Data_Model::HeaderPayloadPair) -> (res: bool) { ... }
  /// 
  /// The semantics of the GUMBO spec function are entirely defined by the developer-supplied implementation.
  pub open spec fn frame_matches_header_payload_pair_spec(
    aframe: open_platform_Data_Model::RawEthernetMessage,
    pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    frame_matches_header_payload_pair__developer_verus(aframe, pair)
  }

  pub open spec fn mavlink_is_v1_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    pair.payload[0] == 254u8
  }

  pub open spec fn mavlink_is_v2_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    pair.payload[0] == 253u8
  }

  pub open spec fn mavlink_v1_length_matches_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    pair.payload_length == two_bytes_to_u16_le_spec(pair.payload[1], 0u8) + 8u16
  }

  pub open spec fn mavlink_v2_unsigned_length_matches_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    (pair.payload[2] == 0u8) &&
      (pair.payload_length == two_bytes_to_u16_le_spec(pair.payload[1], 0u8) + 12u16)
  }

  pub open spec fn mavlink_v2_signed_length_matches_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    (pair.payload[2] == 1u8) &&
      (pair.payload_length == two_bytes_to_u16_le_spec(pair.payload[1], 0u8) + 25u16)
  }

  pub open spec fn mavlink_v2_length_matches_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    mavlink_v2_unsigned_length_matches_spec(pair) || mavlink_v2_signed_length_matches_spec(pair)
  }

  pub open spec fn mavlink_v1_message_id_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> u32
  {
    three_bytes_to_u32_spec(pair.payload[5], 0u8, 0u8)
  }

  pub open spec fn mavlink_v2_message_id_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> u32
  {
    three_bytes_to_u32_spec(pair.payload[7], pair.payload[8], pair.payload[9])
  }

  pub open spec fn mavlink_command_field_present_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    (mavlink_is_v1_spec(pair) &&
      (mavlink_v1_message_id_spec(pair) == 75u32) ==>
      (pair.payload_length >= 35u16)) &&
      (mavlink_is_v1_spec(pair) &&
        (mavlink_v1_message_id_spec(pair) == 76u32) ==>
        (pair.payload_length >= 36u16)) &&
      (mavlink_is_v2_spec(pair) &&
        (mavlink_v2_message_id_spec(pair) == 75u32) ==>
        (pair.payload_length >= 39u16)) &&
      (mavlink_is_v2_spec(pair) &&
        (mavlink_v2_message_id_spec(pair) == 76u32) ==>
        (pair.payload_length >= 40u16))
  }

  pub open spec fn mavlink_wellformed_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    valid_ipv4_udp_header_payload_pair_spec(pair) &&
      ((mavlink_is_v1_spec(pair) &&
        (pair.payload_length >= 8u16) &&
        mavlink_v1_length_matches_spec(pair) ||
        mavlink_is_v2_spec(pair) &&
          (pair.payload_length >= 12u16) &&
          mavlink_v2_length_matches_spec(pair)) &&
        mavlink_command_field_present_spec(pair))
  }

  pub open spec fn mavlink_v1_command_int_is_flash_bootloader_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    mavlink_is_v1_spec(pair) &&
      (mavlink_v1_message_id_spec(pair) == 75u32) &&
      (two_bytes_to_u16_le_spec(pair.payload[33], pair.payload[34]) == 42650u16)
  }

  pub open spec fn mavlink_v1_command_long_is_flash_bootloader_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    mavlink_is_v1_spec(pair) &&
      (mavlink_v1_message_id_spec(pair) == 76u32) &&
      (two_bytes_to_u16_le_spec(pair.payload[34], pair.payload[35]) == 42650u16)
  }

  pub open spec fn mavlink_v2_command_int_is_flash_bootloader_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    mavlink_is_v2_spec(pair) &&
      (mavlink_v2_message_id_spec(pair) == 75u32) &&
      (two_bytes_to_u16_le_spec(pair.payload[37], pair.payload[38]) == 42650u16)
  }

  pub open spec fn mavlink_v2_command_long_is_flash_bootloader_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    mavlink_is_v2_spec(pair) &&
      (mavlink_v2_message_id_spec(pair) == 76u32) &&
      (two_bytes_to_u16_le_spec(pair.payload[38], pair.payload[39]) == 42650u16)
  }

  pub open spec fn mavlink_is_flash_bootloader_command_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    mavlink_wellformed_spec(pair) &&
      (mavlink_v1_command_int_is_flash_bootloader_spec(pair) || mavlink_v1_command_long_is_flash_bootloader_spec(pair) ||
        mavlink_v2_command_int_is_flash_bootloader_spec(pair) ||
        mavlink_v2_command_long_is_flash_bootloader_spec(pair))
  }

  pub open spec fn mavlink_allowed_spec(pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    mavlink_wellformed_spec(pair) && !(mavlink_is_flash_bootloader_command_spec(pair))
  }

  /// Verus wrapper for the GUMBO spec function `test` that delegates to the developer-supplied Verus
  /// specification function that must have the following signature:
  /// 
  ///   pub open spec fn header_payload_pair_reconstructs_frame__developer_verus(
  ///         pair: open_platform_Data_Model::HeaderPayloadPair,
  ///         aframe: open_platform_Data_Model::RawEthernetMessage) -> (res: bool) { ... }
  /// 
  /// The semantics of the GUMBO spec function are entirely defined by the developer-supplied implementation.
  pub open spec fn header_payload_pair_reconstructs_frame_spec(
    pair: open_platform_Data_Model::HeaderPayloadPair,
    aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    header_payload_pair_reconstructs_frame__developer_verus(pair, aframe)
  }

  pub open spec fn rx_allow_outbound_frame_spec(aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    rx_direct_allowed_spec(aframe) || rx_route_to_mavlink_spec(aframe)
  }
  // END MARKER GUMBO VERUS MARKER

  pub open spec fn frame_matches_header_payload_pair__developer_verus(
    aframe: open_platform_Data_Model::RawEthernetMessage,
    pair: open_platform_Data_Model::HeaderPayloadPair) -> bool
  {
    pair.header_length == 42u16 &&
    pair.payload_length <= 1558u16 &&
    (forall |i: int| 0 <= i < 42 ==> aframe[i] == pair.header[i]) &&
    (forall |i: int| 0 <= i < 1558 ==> aframe[i + 42] == pair.payload[i])
  }

  pub open spec fn header_payload_pair_reconstructs_frame__developer_verus(
    pair: open_platform_Data_Model::HeaderPayloadPair,
    aframe: open_platform_Data_Model::RawEthernetMessage) -> bool
  {
    frame_matches_header_payload_pair__developer_verus(aframe, pair)
  }

}
