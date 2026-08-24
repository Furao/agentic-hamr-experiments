// This file will not be overwritten if HAMR codegen is rerun
use data::*;

fn pair_with_payload(payload: &[u8]) -> open_platform_Data_Model::HeaderPayloadPair {
  let mut pair = open_platform_Data_Model::HeaderPayloadPair::default();
  pair.header_length = 42;
  pair.payload_length = payload.len() as u16;
  pair.header[0] = 1;
  pair.header[12] = 8; pair.header[13] = 0;
  pair.header[14] = 0x45; pair.header[23] = 17;
  let ip_length = pair.payload_length + 28;
  let udp_length = pair.payload_length + 8;
  pair.header[16..18].copy_from_slice(&ip_length.to_be_bytes());
  pair.header[38..40].copy_from_slice(&udp_length.to_be_bytes());
  pair.payload[..payload.len()].copy_from_slice(payload);
  pair
}

fn v1(message_id: u8, body_length: u8) -> open_platform_Data_Model::HeaderPayloadPair {
  let mut payload = vec![0u8; body_length as usize + 8];
  payload[0] = 0xfe; payload[1] = body_length; payload[5] = message_id;
  pair_with_payload(&payload)
}

fn v2(message_id: u8, body_length: u8, signed: bool) -> open_platform_Data_Model::HeaderPayloadPair {
  let trailer = if signed { 25 } else { 12 };
  let mut payload = vec![0u8; body_length as usize + trailer];
  payload[0] = 0xfd; payload[1] = body_length;
  payload[2] = if signed { 1 } else { 0 }; payload[7] = message_id;
  pair_with_payload(&payload)
}

fn flash_v1_int() -> open_platform_Data_Model::HeaderPayloadPair {
  let mut pair = v1(75, 27); pair.payload[33] = 0x9a; pair.payload[34] = 0xa6; pair
}
fn flash_v1_long() -> open_platform_Data_Model::HeaderPayloadPair {
  let mut pair = v1(76, 28); pair.payload[34] = 0x9a; pair.payload[35] = 0xa6; pair
}
fn flash_v2_int() -> open_platform_Data_Model::HeaderPayloadPair {
  let mut pair = v2(75, 27, false); pair.payload[37] = 0x9a; pair.payload[38] = 0xa6; pair
}
fn flash_v2_long() -> open_platform_Data_Model::HeaderPayloadPair {
  let mut pair = v2(76, 28, false); pair.payload[38] = 0x9a; pair.payload[39] = 0xa6; pair
}

fn flash_at_superseded_v1_int_offset() -> open_platform_Data_Model::HeaderPayloadPair {
  let mut pair = v1(75, 27); pair.payload[9] = 0x9a; pair.payload[10] = 0xa6; pair
}
fn flash_at_superseded_v1_long_offset() -> open_platform_Data_Model::HeaderPayloadPair {
  let mut pair = v1(76, 28); pair.payload[8] = 0x9a; pair.payload[9] = 0xa6; pair
}
fn flash_at_superseded_v2_int_offset() -> open_platform_Data_Model::HeaderPayloadPair {
  let mut pair = v2(75, 27, false); pair.payload[13] = 0x9a; pair.payload[14] = 0xa6; pair
}
fn flash_at_superseded_v2_long_offset() -> open_platform_Data_Model::HeaderPayloadPair {
  let mut pair = v2(76, 28, false); pair.payload[12] = 0x9a; pair.payload[13] = 0xa6; pair
}

fn reconstructed(pair: open_platform_Data_Model::HeaderPayloadPair) -> open_platform_Data_Model::RawEthernetMessage {
  let mut frame = [0u8; 1600];
  frame[..42].copy_from_slice(&pair.header);
  frame[42..].copy_from_slice(&pair.payload);
  frame
}

fn run_lane(lane: usize, pair: Option<open_platform_Data_Model::HeaderPayloadPair>)
  -> [Option<open_platform_Data_Model::RawEthernetMessage>; 4]
{
  use crate::test::util::test_apis::*;
  crate::seL4_MavlinkFirewall_MavlinkFirewall_initialize();
  put_concrete_inputs(
    if lane == 0 { pair } else { None }, if lane == 1 { pair } else { None },
    if lane == 2 { pair } else { None }, if lane == 3 { pair } else { None });
  crate::seL4_MavlinkFirewall_MavlinkFirewall_timeTriggered();
  [get_EthernetFramesRxOut0(), get_EthernetFramesRxOut1(),
   get_EthernetFramesRxOut2(), get_EthernetFramesRxOut3()]
}

mod tests {
  use super::*;
  use serial_test::serial;

  fn run_lane_with_drop_log(
    lane: usize,
    pair: Option<open_platform_Data_Model::HeaderPayloadPair>)
    -> ([Option<open_platform_Data_Model::RawEthernetMessage>; 4], Vec<u8>)
  {
    crate::logging::take_drop_lanes();
    let outputs = run_lane(lane, pair);
    (outputs, crate::logging::take_drop_lanes())
  }

  #[test] #[serial]
  fn initialization_and_no_input_emit_nothing() {
    for lane in 0..4 {
      let (outputs, drop_lanes) = run_lane_with_drop_log(lane, None);
      assert_eq!(outputs, [None; 4]);
      assert!(drop_lanes.is_empty());
    }
  }

  #[test] #[serial]
  fn allowed_v1_v2_unsigned_and_signed_reconstruct_exactly() {
    for pair in [v1(1, 0), v2(1, 0, false), v2(1, 0, true)] {
      for lane in 0..4 {
        let (outputs, drop_lanes) = run_lane_with_drop_log(lane, Some(pair));
        for i in 0..4 {
          assert_eq!(outputs[i], if i == lane { Some(reconstructed(pair)) } else { None });
        }
        assert!(drop_lanes.is_empty());
      }
    }
  }

  #[test] #[serial]
  fn all_flash_bootloader_encodings_drop_on_every_lane() {
    for pair in [flash_v1_int(), flash_v1_long(), flash_v2_int(), flash_v2_long()] {
      for lane in 0..4 {
        let (outputs, drop_lanes) = run_lane_with_drop_log(lane, Some(pair));
        assert_eq!(outputs, [None; 4]);
        assert_eq!(drop_lanes, vec![lane as u8]);
      }
    }
  }

  #[test] #[serial]
  fn superseded_command_offsets_are_not_blacklisted() {
    for pair in [flash_at_superseded_v1_int_offset(), flash_at_superseded_v1_long_offset(),
                 flash_at_superseded_v2_int_offset(), flash_at_superseded_v2_long_offset()] {
      for lane in 0..4 {
        let (outputs, drop_lanes) = run_lane_with_drop_log(lane, Some(pair));
        for i in 0..4 {
          assert_eq!(outputs[i], if i == lane { Some(reconstructed(pair)) } else { None });
        }
        assert!(drop_lanes.is_empty());
      }
    }
  }

  #[test] #[serial]
  fn malformed_framing_and_declared_lengths_drop() {
    let mut wrong_magic = v1(1, 0); wrong_magic.payload[0] = 0;
    let mut wrong_v1_length = v1(1, 0); wrong_v1_length.payload[1] = 1;
    let mut unsupported_v2_flag = v2(1, 0, false); unsupported_v2_flag.payload[2] = 2;
    let truncated_command = v1(75, 2);
    let mut bad_udp_length = v1(1, 0); bad_udp_length.header[39] += 1;
    let mut bad_header_length = v1(1, 0); bad_header_length.header_length = 41;
    for pair in [wrong_magic, wrong_v1_length, unsupported_v2_flag,
                 truncated_command, bad_udp_length, bad_header_length] {
      let (outputs, drop_lanes) = run_lane_with_drop_log(0, Some(pair));
      assert_eq!(outputs, [None; 4]);
      assert_eq!(drop_lanes, vec![0]);
    }
  }
}

mod GUMBOX_manual_tests {
  use super::*;
  use crate::test::util::cb_apis::{self, HarnessResult};
  use serial_test::serial;

  #[test] #[serial]
  fn initialization_satisfies_oracle() {
    assert!(matches!(cb_apis::testInitializeCB(), HarnessResult::Passed));
  }

  #[test] #[serial]
  fn allowed_blacklisted_and_no_input_satisfy_oracles() {
    for input in [None, Some(v1(1, 0)), Some(v2(1, 0, false)),
                  Some(flash_v1_int()), Some(flash_v1_long()),
                  Some(flash_v2_int()), Some(flash_v2_long())] {
      for lane in 0..4 {
        let result = cb_apis::testComputeCB(
          if lane == 0 { input } else { None }, if lane == 1 { input } else { None },
          if lane == 2 { input } else { None }, if lane == 3 { input } else { None });
        assert!(matches!(result, HarnessResult::Passed));
      }
    }
  }

  #[test] #[serial]
  fn malformed_mavlink_satisfies_drop_oracles_on_every_lane() {
    let mut malformed = v1(1, 0);
    malformed.payload[0] = 0;
    for lane in 0..4 {
      let result = cb_apis::testComputeCB(
        if lane == 0 { Some(malformed) } else { None },
        if lane == 1 { Some(malformed) } else { None },
        if lane == 2 { Some(malformed) } else { None },
        if lane == 3 { Some(malformed) } else { None });
      assert!(matches!(result, HarnessResult::Passed));
    }
  }
}

mod specification_audit_tests {
  use super::*;
  use crate::bridge::seL4_MavlinkFirewall_MavlinkFirewall_GUMBOX as GUMBOX;

  #[test]
  fn reconstruction_oracle_rejects_modified_and_cross_lane_output() {
    let pair = v1(1, 0);
    let frame = reconstructed(pair);
    assert!(GUMBOX::compute_CEP_Post(Some(pair), None, None, None, Some(frame), None, None, None));
    let mut bad_header = frame; bad_header[0] ^= 1;
    assert!(!GUMBOX::compute_CEP_Post(Some(pair), None, None, None, Some(bad_header), None, None, None));
    let mut bad_payload = frame; bad_payload[42] ^= 1;
    assert!(!GUMBOX::compute_CEP_Post(Some(pair), None, None, None, Some(bad_payload), None, None, None));
    assert!(!GUMBOX::compute_CEP_Post(Some(pair), None, None, None, None, Some(frame), None, None));
  }

  #[test]
  fn strengthened_precondition_rejects_inconsistent_transport_lengths() {
    let mut pair = v1(1, 0); pair.header[39] += 1;
    assert!(!GUMBOX::compute_CEP_Pre(Some(pair), None, None, None));
  }


  #[test]
  fn corrected_offsets_are_blacklisted_and_superseded_offsets_are_allowed() {
    for pair in [flash_v1_int(), flash_v1_long(), flash_v2_int(), flash_v2_long()] {
      assert!(GUMBOX::compute_CEP_Pre(Some(pair), None, None, None));
      assert!(GUMBOX::compute_CEP_Post(Some(pair), None, None, None, None, None, None, None));
      assert!(!GUMBOX::compute_CEP_Post(
        Some(pair), None, None, None, Some(reconstructed(pair)), None, None, None));
    }
    for pair in [flash_at_superseded_v1_int_offset(), flash_at_superseded_v1_long_offset(),
                 flash_at_superseded_v2_int_offset(), flash_at_superseded_v2_long_offset()] {
      let frame = reconstructed(pair);
      assert!(GUMBOX::compute_CEP_Pre(Some(pair), None, None, None));
      assert!(GUMBOX::compute_CEP_Post(Some(pair), None, None, None, Some(frame), None, None, None));
      assert!(!GUMBOX::compute_CEP_Post(Some(pair), None, None, None, None, None, None, None));
    }
  }
}

mod GUMBOX_tests {
  use super::*;
  use serial_test::serial;
  use proptest::prelude::*;
  use crate::test::util::cb_apis::{self, HarnessResult};

  proptest! {
    #![proptest_config(ProptestConfig { cases: 64, .. ProptestConfig::default() })]
    #[test] #[serial]
    fn permitted_v1_ids_reconstruct(message_id in 0u8..=255u8) {
      let pair = v1(message_id, 0);
      let result = cb_apis::testComputeCB(Some(pair), None, None, None);
      prop_assert!(matches!(result, HarnessResult::Passed));
    }
  }
}
