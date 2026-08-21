// This file will not be overwritten if HAMR codegen is rerun

use data::*;

fn base_frame() -> open_platform_Data_Model::RawEthernetMessage {
    let mut frame = [0u8; 1600];
    frame[0..6].copy_from_slice(&[0x10, 0x20, 0x30, 0x40, 0x50, 0x60]);
    frame[6..12].copy_from_slice(&[0x02, 0x03, 0x04, 0x05, 0x06, 0x07]);
    frame
}

fn arp_frame() -> open_platform_Data_Model::RawEthernetMessage {
    let mut frame = base_frame();
    frame[12..14].copy_from_slice(&[0x08, 0x06]);
    frame[14..18].copy_from_slice(&[0x00, 0x01, 0x08, 0x00]);
    frame[20..22].copy_from_slice(&[0x00, 0x01]);
    frame
}

fn udp_frame(source_port: u16, destination_port: u16, payload_length: u16, fill: u8)
    -> open_platform_Data_Model::RawEthernetMessage
{
    let mut frame = base_frame();
    frame[12..14].copy_from_slice(&[0x08, 0x00]);
    frame[14] = 0x45;
    let udp_length = payload_length + 8;
    let ipv4_length = udp_length + 20;
    frame[16..18].copy_from_slice(&ipv4_length.to_be_bytes());
    frame[23] = 0x11;
    frame[34..36].copy_from_slice(&source_port.to_be_bytes());
    frame[36..38].copy_from_slice(&destination_port.to_be_bytes());
    frame[38..40].copy_from_slice(&udp_length.to_be_bytes());
    for byte in &mut frame[42..42 + payload_length as usize] { *byte = fill; }
    frame
}

fn tcp_frame() -> open_platform_Data_Model::RawEthernetMessage {
    let mut frame = base_frame();
    frame[12..14].copy_from_slice(&[0x08, 0x00]);
    frame[14] = 0x45;
    frame[16..18].copy_from_slice(&40u16.to_be_bytes());
    frame[23] = 0x06;
    frame[36..38].copy_from_slice(&5760u16.to_be_bytes());
    frame
}

fn run(inputs: [Option<open_platform_Data_Model::RawEthernetMessage>; 4]) {
    use crate::test::util::test_apis;
    crate::seL4_RxFirewall_RxFirewall_initialize();
    test_apis::put_concrete_inputs(inputs[0], inputs[1], inputs[2], inputs[3]);
    crate::seL4_RxFirewall_RxFirewall_timeTriggered();
}

mod manual_tests {
    use super::*;
    use crate::test::util::test_apis;
    use serial_test::serial;

    #[test]
    #[serial]
    fn no_input_has_no_output() {
        run([None, None, None, None]);
        assert!(test_apis::get_EthernetFramesRxOut0().is_none());
        assert!(test_apis::get_EthernetFramesRxOut1().is_none());
        assert!(test_apis::get_EthernetFramesRxOut2().is_none());
        assert!(test_apis::get_EthernetFramesRxOut3().is_none());
        assert!(test_apis::get_MavlinkFramesOut0().is_none());
        assert!(test_apis::get_MavlinkFramesOut1().is_none());
        assert!(test_apis::get_MavlinkFramesOut2().is_none());
        assert!(test_apis::get_MavlinkFramesOut3().is_none());
    }

    #[test]
    #[serial]
    fn arp_and_direct_udp_pass_only_direct() {
        let arp = arp_frame();
        let udp = udp_frame(1234, 68, 16, 0xA5);
        run([Some(arp), Some(udp), None, None]);
        assert_eq!(test_apis::get_EthernetFramesRxOut0(), Some(arp));
        assert_eq!(test_apis::get_EthernetFramesRxOut1(), Some(udp));
        assert!(test_apis::get_MavlinkFramesOut0().is_none());
        assert!(test_apis::get_MavlinkFramesOut1().is_none());
    }

    #[test]
    #[serial]
    fn inbound_tcp_is_always_dropped() {
        run([Some(tcp_frame()), None, None, None]);
        assert!(test_apis::get_EthernetFramesRxOut0().is_none());
        assert!(test_apis::get_MavlinkFramesOut0().is_none());
    }

    #[test]
    #[serial]
    fn malformed_udp_lengths_are_dropped() {
        let mut frame = udp_frame(14550, 14562, 16, 0xFE);
        frame[38..40].copy_from_slice(&23u16.to_be_bytes());
        run([Some(frame), None, None, None]);
        assert!(test_apis::get_EthernetFramesRxOut0().is_none());
        assert!(test_apis::get_MavlinkFramesOut0().is_none());
    }

    #[test]
    #[serial]
    fn mavlink_route_splits_each_lane_without_cross_pairing() {
        let frames = [
            udp_frame(14550, 14562, 8, 0x10),
            udp_frame(14550, 14562, 9, 0x21),
            udp_frame(14550, 14562, 10, 0x32),
            udp_frame(14550, 14562, 11, 0x43),
        ];
        run([Some(frames[0]), Some(frames[1]), Some(frames[2]), Some(frames[3])]);
        let pairs = [
            test_apis::get_MavlinkFramesOut0().unwrap(),
            test_apis::get_MavlinkFramesOut1().unwrap(),
            test_apis::get_MavlinkFramesOut2().unwrap(),
            test_apis::get_MavlinkFramesOut3().unwrap(),
        ];
        for lane in 0..4 {
            assert!(match lane {
                0 => test_apis::get_EthernetFramesRxOut0().is_none(),
                1 => test_apis::get_EthernetFramesRxOut1().is_none(),
                2 => test_apis::get_EthernetFramesRxOut2().is_none(),
                _ => test_apis::get_EthernetFramesRxOut3().is_none(),
            });
            assert_eq!(pairs[lane].header, frames[lane][0..42]);
            assert_eq!(pairs[lane].payload, frames[lane][42..1600]);
            assert_eq!(pairs[lane].header_length, 42);
            assert_eq!(pairs[lane].payload_length, 8 + lane as u16);
        }
    }

    #[test]
    #[serial]
    fn every_lane_exercises_direct_and_drop_routes() {
        for lane in 0..4 {
            let direct = udp_frame(1200 + lane as u16, 68, 4, lane as u8);
            let mut inputs = [None; 4];
            inputs[lane] = Some(direct);
            run(inputs);
            let direct_out = match lane {
                0 => test_apis::get_EthernetFramesRxOut0(),
                1 => test_apis::get_EthernetFramesRxOut1(),
                2 => test_apis::get_EthernetFramesRxOut2(),
                _ => test_apis::get_EthernetFramesRxOut3(),
            };
            assert_eq!(direct_out, Some(direct));

            let mut inputs = [None; 4];
            inputs[lane] = Some(tcp_frame());
            run(inputs);
            let direct_out = match lane {
                0 => test_apis::get_EthernetFramesRxOut0(),
                1 => test_apis::get_EthernetFramesRxOut1(),
                2 => test_apis::get_EthernetFramesRxOut2(),
                _ => test_apis::get_EthernetFramesRxOut3(),
            };
            let mavlink_out = match lane {
                0 => test_apis::get_MavlinkFramesOut0(),
                1 => test_apis::get_MavlinkFramesOut1(),
                2 => test_apis::get_MavlinkFramesOut2(),
                _ => test_apis::get_MavlinkFramesOut3(),
            };
            assert!(direct_out.is_none() && mavlink_out.is_none());
        }
    }
}

mod gumbox_manual_tests {
    use super::*;
    use crate::test::util::cb_apis::{self, HarnessResult};
    use serial_test::serial;

    fn passed(result: HarnessResult) { assert!(matches!(result, HarnessResult::Passed)); }

    #[test]
    #[serial]
    fn initialization_contract_passes() {
        passed(cb_apis::testInitializeCB());
    }

    #[test]
    #[serial]
    fn contract_partition_examples_all_pass() {
        for lane in 0..4 {
            for frame in [
                arp_frame(),
                udp_frame(1200 + lane as u16, 68, 4, 1),
                udp_frame(14550, 14562, 12, 2),
                tcp_frame(),
            ] {
                let mut inputs = [None; 4];
                inputs[lane] = Some(frame);
                passed(cb_apis::testComputeCB(inputs[0], inputs[1], inputs[2], inputs[3]));
            }
        }
        passed(cb_apis::testComputeCB(None, None, None, None));
    }
}

mod specification_audit_tests {
    use super::*;
    use crate::component::seL4_RxFirewall_RxFirewall_app::{classify_frame, RxRoute};

    fn pair_for(frame: open_platform_Data_Model::RawEthernetMessage)
        -> open_platform_Data_Model::HeaderPayloadPair
    {
        match classify_frame(frame) {
            RxRoute::Mavlink(pair) => pair,
            _ => panic!("expected MAVLink route"),
        }
    }

    #[test]
    fn relation_rejects_wrong_header_payload_and_length() {
        let frame = udp_frame(14550, 14562, 12, 0xFD);
        let pair = pair_for(frame);
        assert!(GumboLib::frame_matches_header_payload_pair(frame, pair));
        let mut wrong_header = pair;
        wrong_header.header[3] ^= 1;
        assert!(!GumboLib::frame_matches_header_payload_pair(frame, wrong_header));
        let mut wrong_payload = pair;
        wrong_payload.payload[5] ^= 1;
        assert!(!GumboLib::frame_matches_header_payload_pair(frame, wrong_payload));
        let mut wrong_length = pair;
        wrong_length.payload_length = 1559;
        assert!(!GumboLib::frame_matches_header_payload_pair(frame, wrong_length));
    }

    #[test]
    fn relation_rejects_cross_lane_pairing_and_truncation() {
        let frame_a = udp_frame(14550, 14562, 8, 0xAA);
        let frame_b = udp_frame(14550, 14562, 8, 0xBB);
        assert!(!GumboLib::frame_matches_header_payload_pair(frame_a, pair_for(frame_b)));
        let mut truncated = frame_a;
        truncated[38..40].copy_from_slice(&7u16.to_be_bytes());
        assert!(matches!(classify_frame(truncated), RxRoute::Drop));
    }
}

mod property_tests {
    use super::*;
    use crate::component::seL4_RxFirewall_RxFirewall_app::{classify_frame, RxRoute};
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn routed_payload_round_trips(fill in any::<u8>(), len in 1u16..=128u16) {
            let frame = udp_frame(14550, 14562, len, fill);
            match classify_frame(frame) {
                RxRoute::Mavlink(pair) => {
                    prop_assert_eq!(pair.payload_length, len);
                    prop_assert!(GumboLib::frame_matches_header_payload_pair(frame, pair));
                }
                _ => prop_assert!(false, "valid MAVLink UDP frame was not routed"),
            }
        }

        #[test]
        fn arbitrary_tcp_destination_is_dropped(port in any::<u16>()) {
            let mut frame = tcp_frame();
            frame[36..38].copy_from_slice(&port.to_be_bytes());
            prop_assert!(matches!(classify_frame(frame), RxRoute::Drop));
        }
    }
}
