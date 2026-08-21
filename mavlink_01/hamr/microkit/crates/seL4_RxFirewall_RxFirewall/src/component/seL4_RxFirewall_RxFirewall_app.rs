#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

// This file will not be overwritten if codegen is rerun

use crate::bridge::seL4_RxFirewall_RxFirewall_api::*;
use data::*;
#[cfg(feature = "sel4")]
// #[allow(unused_imports)]
use log::{debug, error, info, trace, warn};
use vstd::prelude::*;
use firewall_core::{EthFrame, Ipv4ProtoPacket, PacketType};

verus! {
    #[verifier::external_body]
    fn info(s: &str) {
        #[cfg(feature = "sel4")]
        info!("{s}");
    }

    #[verifier::external_body]
    fn trace(s: &str) {
        #[cfg(feature = "sel4")]
        trace!("{s}");
    }

    #[verifier::external_body]
    fn warn_channel(channel: microkit_channel) {
        #[cfg(feature = "sel4")]
        warn!("Unexpected channel {}", channel)
    }

    pub struct seL4_RxFirewall_RxFirewall {}

    pub enum RxRoute {
        Direct(open_platform_Data_Model::RawEthernetMessage),
        Mavlink(open_platform_Data_Model::HeaderPayloadPair),
        Drop,
    }

    /// Array copying remains the only trusted implementation boundary because
    /// the current GUMBO array-index rewriter cannot express this relation.
    #[verifier::external_body]
    pub fn split_frame(
        frame: open_platform_Data_Model::RawEthernetMessage,
        payload_length: u16) -> (pair: open_platform_Data_Model::HeaderPayloadPair)
        requires
            payload_length <= 1558u16,
            GumboLib::valid_ipv4_udp_spec(frame),
            GumboLib::two_bytes_to_u16_be_spec(frame[38], frame[39]) == payload_length + 8u16,
        ensures
            GumboLib::frame_matches_header_payload_pair_spec(frame, pair),
            GumboLib::valid_ipv4_udp_header_payload_pair_spec(pair),
            pair.payload_length == payload_length,
    {
        let mut header = [0u8; 42];
        let mut payload = [0u8; 1558];
        header.copy_from_slice(&frame[0..42]);
        payload.copy_from_slice(&frame[42..1600]);
        open_platform_Data_Model::HeaderPayloadPair {
            header,
            header_length: 42u16,
            payload,
            payload_length,
        }
    }

    pub fn classify_frame(
        frame: open_platform_Data_Model::RawEthernetMessage) -> (route: RxRoute)
        ensures
            GumboLib::rx_direct_allowed_spec(frame) ==>
                route is Direct && route->Direct_0 == frame,
            GumboLib::rx_route_to_mavlink_spec(frame) ==>
                route is Mavlink &&
                GumboLib::frame_matches_header_payload_pair_spec(frame, route->Mavlink_0) &&
                GumboLib::valid_ipv4_udp_header_payload_pair_spec(route->Mavlink_0),
            !GumboLib::rx_allow_outbound_frame_spec(frame) ==> route is Drop,
    {
        seL4_RxFirewall_RxFirewall::classify_frame(frame)
    }

impl seL4_RxFirewall_RxFirewall {
    pub const fn new() -> Self {
        Self {}
    }

    pub fn get_frame_packet(
        frame: &open_platform_Data_Model::RawEthernetMessage) -> (r: Option<EthFrame>)
        ensures
            GumboLib::valid_arp_spec(*frame) == firewall_core::res_is_arp(r),
            GumboLib::valid_ipv4_udp_spec(*frame) == firewall_core::res_is_udp(r),
            GumboLib::valid_ipv4_tcp_spec(*frame) == firewall_core::res_is_tcp(r),
            GumboLib::valid_ipv4_udp_spec(*frame) ==>
                firewall_core::udp_port_bytes_match(frame, r),
            GumboLib::valid_ipv4_udp_spec(*frame) ==>
                firewall_core::udp_source_port_bytes_match(frame, r),
            GumboLib::valid_ipv4_udp_spec(*frame) ==>
                firewall_core::udp_length_bytes_match(frame, r),
    {
        EthFrame::parse(frame)
    }

    pub fn classify_frame(
        frame: open_platform_Data_Model::RawEthernetMessage) -> (route: RxRoute)
        ensures
            GumboLib::rx_direct_allowed_spec(frame) ==>
                route is Direct && route->Direct_0 == frame,
            GumboLib::rx_route_to_mavlink_spec(frame) ==>
                route is Mavlink &&
                GumboLib::frame_matches_header_payload_pair_spec(frame, route->Mavlink_0) &&
                GumboLib::valid_ipv4_udp_header_payload_pair_spec(route->Mavlink_0),
            !GumboLib::rx_allow_outbound_frame_spec(frame) ==> route is Drop,
    {
        match Self::get_frame_packet(&frame) {
            Some(eth) => match eth.eth_type {
                PacketType::Arp(_) => {
                    assert(GumboLib::valid_arp_spec(frame));
                    assert(GumboLib::rx_direct_allowed_spec(frame));
                    assert(GumboLib::rx_allow_outbound_frame_spec(frame));
                    RxRoute::Direct(frame)
                },
                PacketType::Ipv4(ip) => match ip.protocol {
                    Ipv4ProtoPacket::Udp(udp) => {
                        assert(GumboLib::valid_ipv4_udp_spec(frame));
                        if udp.src_port == 14550u16 && udp.dst_port == 14562u16 {
                            assert(GumboLib::rx_route_to_mavlink_spec(frame));
                            assert(GumboLib::rx_allow_outbound_frame_spec(frame));
                            RxRoute::Mavlink(split_frame(frame, udp.length - 8u16))
                        } else if udp.src_port != 14550u16 && udp.dst_port == 68u16 {
                            assert(GumboLib::udp_destination_port_spec(frame) == udp.dst_port);
                            assert(GumboLib::UDP_ALLOWED_PORTS_spec()[0] == 68u16);
                            assert(GumboLib::udp_is_valid_dst_port_spec(frame));
                            assert(GumboLib::rx_direct_udp_allowed_spec(frame));
                            assert(GumboLib::rx_direct_allowed_spec(frame));
                            assert(GumboLib::rx_allow_outbound_frame_spec(frame));
                            RxRoute::Direct(frame)
                        } else {
                            RxRoute::Drop
                        }
                    },
                    _ => RxRoute::Drop,
                },
                PacketType::Ipv6 => RxRoute::Drop,
            },
            None => RxRoute::Drop,
        }
    }

    pub fn initialize<API: seL4_RxFirewall_RxFirewall_Put_Api>(
      &mut self,
      api: &mut seL4_RxFirewall_RxFirewall_Application_Api<API>)
    {
      info("initialize entrypoint invoked");
    }

    pub fn timeTriggered<API: seL4_RxFirewall_RxFirewall_Full_Api> (
      &mut self,
      api: &mut seL4_RxFirewall_RxFirewall_Application_Api<API>)
      requires
        // BEGIN MARKER TIME TRIGGERED REQUIRES
        // assume AADL_Requirement
        //   All outgoing event ports must be empty
        old(api).EthernetFramesRxOut0.is_none(),
        old(api).EthernetFramesRxOut1.is_none(),
        old(api).EthernetFramesRxOut2.is_none(),
        old(api).EthernetFramesRxOut3.is_none(),
        old(api).MavlinkFramesOut0.is_none(),
        old(api).MavlinkFramesOut1.is_none(),
        old(api).MavlinkFramesOut2.is_none(),
        old(api).MavlinkFramesOut3.is_none(),
        // END MARKER TIME TRIGGERED REQUIRES
      ensures
        // BEGIN MARKER TIME TRIGGERED ENSURES
        // guarantee hlr_05_rx0_copy_arp
        api.EthernetFramesRxIn0.is_some() && GumboLib::valid_arp_spec(api.EthernetFramesRxIn0.unwrap()) ==>
          api.EthernetFramesRxOut0.is_some() &&
            (api.EthernetFramesRxOut0.unwrap() == api.EthernetFramesRxIn0.unwrap()) &&
            api.MavlinkFramesOut0.is_none(),
        // guarantee hlr_13_rx0_copy_allowed_udp
        api.EthernetFramesRxIn0.is_some() && GumboLib::rx_direct_udp_allowed_spec(api.EthernetFramesRxIn0.unwrap()) ==>
          api.EthernetFramesRxOut0.is_some() &&
            (api.EthernetFramesRxOut0.unwrap() == api.EthernetFramesRxIn0.unwrap()) &&
            api.MavlinkFramesOut0.is_none(),
        // guarantee hlr_18_rx0_route_mavlink
        api.EthernetFramesRxIn0.is_some() && GumboLib::rx_route_to_mavlink_spec(api.EthernetFramesRxIn0.unwrap()) ==>
          api.EthernetFramesRxOut0.is_none() && api.MavlinkFramesOut0.is_some() &&
            GumboLib::frame_matches_header_payload_pair_spec(api.EthernetFramesRxIn0.unwrap(), api.MavlinkFramesOut0.unwrap()),
        // guarantee hlr_15_rx0_drop_disallowed
        api.EthernetFramesRxIn0.is_some() && !(GumboLib::rx_allow_outbound_frame_spec(api.EthernetFramesRxIn0.unwrap())) ==>
          api.EthernetFramesRxOut0.is_none() && api.MavlinkFramesOut0.is_none(),
        // guarantee hlr_17_rx0_no_input
        !(api.EthernetFramesRxIn0.is_some()) ==>
          api.EthernetFramesRxOut0.is_none() && api.MavlinkFramesOut0.is_none(),
        // guarantee hlr_05_rx1_copy_arp
        api.EthernetFramesRxIn1.is_some() && GumboLib::valid_arp_spec(api.EthernetFramesRxIn1.unwrap()) ==>
          api.EthernetFramesRxOut1.is_some() &&
            (api.EthernetFramesRxOut1.unwrap() == api.EthernetFramesRxIn1.unwrap()) &&
            api.MavlinkFramesOut1.is_none(),
        // guarantee hlr_13_rx1_copy_allowed_udp
        api.EthernetFramesRxIn1.is_some() && GumboLib::rx_direct_udp_allowed_spec(api.EthernetFramesRxIn1.unwrap()) ==>
          api.EthernetFramesRxOut1.is_some() &&
            (api.EthernetFramesRxOut1.unwrap() == api.EthernetFramesRxIn1.unwrap()) &&
            api.MavlinkFramesOut1.is_none(),
        // guarantee hlr_18_rx1_route_mavlink
        api.EthernetFramesRxIn1.is_some() && GumboLib::rx_route_to_mavlink_spec(api.EthernetFramesRxIn1.unwrap()) ==>
          api.EthernetFramesRxOut1.is_none() && api.MavlinkFramesOut1.is_some() &&
            GumboLib::frame_matches_header_payload_pair_spec(api.EthernetFramesRxIn1.unwrap(), api.MavlinkFramesOut1.unwrap()),
        // guarantee hlr_15_rx1_drop_disallowed
        api.EthernetFramesRxIn1.is_some() && !(GumboLib::rx_allow_outbound_frame_spec(api.EthernetFramesRxIn1.unwrap())) ==>
          api.EthernetFramesRxOut1.is_none() && api.MavlinkFramesOut1.is_none(),
        // guarantee hlr_17_rx1_no_input
        !(api.EthernetFramesRxIn1.is_some()) ==>
          api.EthernetFramesRxOut1.is_none() && api.MavlinkFramesOut1.is_none(),
        // guarantee hlr_05_rx2_copy_arp
        api.EthernetFramesRxIn2.is_some() && GumboLib::valid_arp_spec(api.EthernetFramesRxIn2.unwrap()) ==>
          api.EthernetFramesRxOut2.is_some() &&
            (api.EthernetFramesRxOut2.unwrap() == api.EthernetFramesRxIn2.unwrap()) &&
            api.MavlinkFramesOut2.is_none(),
        // guarantee hlr_13_rx2_copy_allowed_udp
        api.EthernetFramesRxIn2.is_some() && GumboLib::rx_direct_udp_allowed_spec(api.EthernetFramesRxIn2.unwrap()) ==>
          api.EthernetFramesRxOut2.is_some() &&
            (api.EthernetFramesRxOut2.unwrap() == api.EthernetFramesRxIn2.unwrap()) &&
            api.MavlinkFramesOut2.is_none(),
        // guarantee hlr_18_rx2_route_mavlink
        api.EthernetFramesRxIn2.is_some() && GumboLib::rx_route_to_mavlink_spec(api.EthernetFramesRxIn2.unwrap()) ==>
          api.EthernetFramesRxOut2.is_none() && api.MavlinkFramesOut2.is_some() &&
            GumboLib::frame_matches_header_payload_pair_spec(api.EthernetFramesRxIn2.unwrap(), api.MavlinkFramesOut2.unwrap()),
        // guarantee hlr_15_rx2_drop_disallowed
        api.EthernetFramesRxIn2.is_some() && !(GumboLib::rx_allow_outbound_frame_spec(api.EthernetFramesRxIn2.unwrap())) ==>
          api.EthernetFramesRxOut2.is_none() && api.MavlinkFramesOut2.is_none(),
        // guarantee hlr_17_rx2_no_input
        !(api.EthernetFramesRxIn2.is_some()) ==>
          api.EthernetFramesRxOut2.is_none() && api.MavlinkFramesOut2.is_none(),
        // guarantee hlr_05_rx3_copy_arp
        api.EthernetFramesRxIn3.is_some() && GumboLib::valid_arp_spec(api.EthernetFramesRxIn3.unwrap()) ==>
          api.EthernetFramesRxOut3.is_some() &&
            (api.EthernetFramesRxOut3.unwrap() == api.EthernetFramesRxIn3.unwrap()) &&
            api.MavlinkFramesOut3.is_none(),
        // guarantee hlr_13_rx3_copy_allowed_udp
        api.EthernetFramesRxIn3.is_some() && GumboLib::rx_direct_udp_allowed_spec(api.EthernetFramesRxIn3.unwrap()) ==>
          api.EthernetFramesRxOut3.is_some() &&
            (api.EthernetFramesRxOut3.unwrap() == api.EthernetFramesRxIn3.unwrap()) &&
            api.MavlinkFramesOut3.is_none(),
        // guarantee hlr_18_rx3_route_mavlink
        api.EthernetFramesRxIn3.is_some() && GumboLib::rx_route_to_mavlink_spec(api.EthernetFramesRxIn3.unwrap()) ==>
          api.EthernetFramesRxOut3.is_none() && api.MavlinkFramesOut3.is_some() &&
            GumboLib::frame_matches_header_payload_pair_spec(api.EthernetFramesRxIn3.unwrap(), api.MavlinkFramesOut3.unwrap()),
        // guarantee hlr_15_rx3_drop_disallowed
        api.EthernetFramesRxIn3.is_some() && !(GumboLib::rx_allow_outbound_frame_spec(api.EthernetFramesRxIn3.unwrap())) ==>
          api.EthernetFramesRxOut3.is_none() && api.MavlinkFramesOut3.is_none(),
        // guarantee hlr_17_rx3_no_input
        !(api.EthernetFramesRxIn3.is_some()) ==>
          api.EthernetFramesRxOut3.is_none() && api.MavlinkFramesOut3.is_none(),
        // END MARKER TIME TRIGGERED ENSURES
    {
        trace("compute entrypoint invoked");

        if let Some(frame) = api.get_EthernetFramesRxIn0() {
            match classify_frame(frame) {
                RxRoute::Direct(value) => api.put_EthernetFramesRxOut0(value),
                RxRoute::Mavlink(value) => api.put_MavlinkFramesOut0(value),
                RxRoute::Drop => info("lane 0 frame dropped"),
            }
        }

        if let Some(frame) = api.get_EthernetFramesRxIn1() {
            match classify_frame(frame) {
                RxRoute::Direct(value) => api.put_EthernetFramesRxOut1(value),
                RxRoute::Mavlink(value) => api.put_MavlinkFramesOut1(value),
                RxRoute::Drop => info("lane 1 frame dropped"),
            }
        }

        if let Some(frame) = api.get_EthernetFramesRxIn2() {
            match classify_frame(frame) {
                RxRoute::Direct(value) => api.put_EthernetFramesRxOut2(value),
                RxRoute::Mavlink(value) => api.put_MavlinkFramesOut2(value),
                RxRoute::Drop => info("lane 2 frame dropped"),
            }
        }

        if let Some(frame) = api.get_EthernetFramesRxIn3() {
            match classify_frame(frame) {
                RxRoute::Direct(value) => api.put_EthernetFramesRxOut3(value),
                RxRoute::Mavlink(value) => api.put_MavlinkFramesOut3(value),
                RxRoute::Drop => info("lane 3 frame dropped"),
            }
        }
    }

    pub fn notify(
      &mut self,
      channel: microkit_channel)
    {
      // this method is called when the monitor does not handle the passed in channel
      match channel {
        _ => {
            warn_channel(channel);
        }
      }
    }

    // BEGIN MARKER GUMBO METHODS
    // pub open spec fn TCP_ALLOWED_PORTS() -> open_platform_Data_Model::u16Array
    // {
    //   [5760u16]
    // }

    // pub open spec fn UDP_ALLOWED_PORTS() -> open_platform_Data_Model::u16Array
    // {
    //   [68u16]
    // }
    // END MARKER GUMBO METHODS
  }

}
