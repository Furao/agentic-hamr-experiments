package open_platform_Software {
    private import HAMR::*;
    private import open_platform_Data_Model::*;

    part def LowLevelEthernetDriver :> Thread {
        attribute :>> Dispatch_Protocol = Supported_Dispatch_Protocols::Periodic;
        attribute :>> Period = 1000 [ms]; 
        attribute :>> Compute_Execution_Time = 300[ms] .. 300[ms];
        attribute :>> Implementation_Language = Rust;
        attribute :>> Stack_Size = 1048576[byte];

        port EthernetFramesRx0: EventDataPort {out :>> type : RawEthernetMessage; }
        port EthernetFramesRx1: EventDataPort {out :>> type : RawEthernetMessage; }
        port EthernetFramesRx2: EventDataPort {out :>> type : RawEthernetMessage; } 
        port EthernetFramesRx3: EventDataPort {out :>> type : RawEthernetMessage; }
        port EthernetFramesTx0: EventDataPort {in :>> type : SizedEthernetMessage_Impl; }
        port EthernetFramesTx1: EventDataPort {in :>> type : SizedEthernetMessage_Impl; }
        port EthernetFramesTx2: EventDataPort {in :>> type : SizedEthernetMessage_Impl; }
        port EthernetFramesTx3: EventDataPort {in :>> type : SizedEthernetMessage_Impl; }
    }

    part def RxFirewall :> Thread {
        port EthernetFramesRxIn0: EventDataPort {in :>> type : RawEthernetMessage; }
        port EthernetFramesRxIn1: EventDataPort {in :>> type : RawEthernetMessage; }
        port EthernetFramesRxIn2: EventDataPort {in :>> type : RawEthernetMessage; } 
        port EthernetFramesRxIn3: EventDataPort {in :>> type : RawEthernetMessage; }
        port EthernetFramesRxOut0 : EventDataPort { out :>> type : RawEthernetMessage; }
        port EthernetFramesRxOut1 : EventDataPort { out :>> type : RawEthernetMessage; }
        port EthernetFramesRxOut2 : EventDataPort { out :>> type : RawEthernetMessage; }
        port EthernetFramesRxOut3 : EventDataPort { out :>> type : RawEthernetMessage; }
        port MavlinkFramesOut0 : EventDataPort { out :>> type : HeaderPayloadPair; }
        port MavlinkFramesOut1 : EventDataPort { out :>> type : HeaderPayloadPair; }
        port MavlinkFramesOut2 : EventDataPort { out :>> type : HeaderPayloadPair; }
        port MavlinkFramesOut3 : EventDataPort { out :>> type : HeaderPayloadPair; }

        attribute :>> Dispatch_Protocol = Supported_Dispatch_Protocols::Periodic;
        attribute :>> Period = 1000[ms]; 
        attribute :>> Compute_Execution_Time =  300[ms] .. 300[ms];
        attribute :>> Stack_Size = 1048576[byte];
        attribute :>> Implementation_Language = Rust;			

        language "GUMBO" /*{

        integration
            guarantee hlr_05_13_direct0_is_allowed: GumboLib::GUMBO__Library::rx_direct_allowed(EthernetFramesRxOut0);
            guarantee hlr_05_13_direct1_is_allowed: GumboLib::GUMBO__Library::rx_direct_allowed(EthernetFramesRxOut1);
            guarantee hlr_05_13_direct2_is_allowed: GumboLib::GUMBO__Library::rx_direct_allowed(EthernetFramesRxOut2);
            guarantee hlr_05_13_direct3_is_allowed: GumboLib::GUMBO__Library::rx_direct_allowed(EthernetFramesRxOut3);
            guarantee hlr_18_mav0_is_valid_ipv4_udp_pair: GumboLib::GUMBO__Library::valid_ipv4_udp_header_payload_pair(MavlinkFramesOut0);
            guarantee hlr_18_mav1_is_valid_ipv4_udp_pair: GumboLib::GUMBO__Library::valid_ipv4_udp_header_payload_pair(MavlinkFramesOut1);
            guarantee hlr_18_mav2_is_valid_ipv4_udp_pair: GumboLib::GUMBO__Library::valid_ipv4_udp_header_payload_pair(MavlinkFramesOut2);
            guarantee hlr_18_mav3_is_valid_ipv4_udp_pair: GumboLib::GUMBO__Library::valid_ipv4_udp_header_payload_pair(MavlinkFramesOut3);

        compute
            guarantee hlr_05_rx0_copy_arp:
              HasEvent(EthernetFramesRxIn0) and GumboLib::GUMBO__Library::valid_arp(EthernetFramesRxIn0) implies
                HasEvent(EthernetFramesRxOut0) and EthernetFramesRxOut0 == EthernetFramesRxIn0 and NoSend(MavlinkFramesOut0);
            guarantee hlr_13_rx0_copy_allowed_udp:
              HasEvent(EthernetFramesRxIn0) and GumboLib::GUMBO__Library::rx_direct_udp_allowed(EthernetFramesRxIn0) implies
                HasEvent(EthernetFramesRxOut0) and EthernetFramesRxOut0 == EthernetFramesRxIn0 and NoSend(MavlinkFramesOut0);
            guarantee hlr_18_rx0_route_mavlink:
              HasEvent(EthernetFramesRxIn0) and GumboLib::GUMBO__Library::rx_route_to_mavlink(EthernetFramesRxIn0) implies
                NoSend(EthernetFramesRxOut0) and HasEvent(MavlinkFramesOut0) and
                GumboLib::GUMBO__Library::frame_matches_header_payload_pair(EthernetFramesRxIn0, MavlinkFramesOut0);
            guarantee hlr_15_rx0_drop_disallowed:
              HasEvent(EthernetFramesRxIn0) and not GumboLib::GUMBO__Library::rx_allow_outbound_frame(EthernetFramesRxIn0) implies
                NoSend(EthernetFramesRxOut0) and NoSend(MavlinkFramesOut0);
            guarantee hlr_17_rx0_no_input:
              not HasEvent(EthernetFramesRxIn0) implies NoSend(EthernetFramesRxOut0) and NoSend(MavlinkFramesOut0);

            guarantee hlr_05_rx1_copy_arp:
              HasEvent(EthernetFramesRxIn1) and GumboLib::GUMBO__Library::valid_arp(EthernetFramesRxIn1) implies
                HasEvent(EthernetFramesRxOut1) and EthernetFramesRxOut1 == EthernetFramesRxIn1 and NoSend(MavlinkFramesOut1);
            guarantee hlr_13_rx1_copy_allowed_udp:
              HasEvent(EthernetFramesRxIn1) and GumboLib::GUMBO__Library::rx_direct_udp_allowed(EthernetFramesRxIn1) implies
                HasEvent(EthernetFramesRxOut1) and EthernetFramesRxOut1 == EthernetFramesRxIn1 and NoSend(MavlinkFramesOut1);
            guarantee hlr_18_rx1_route_mavlink:
              HasEvent(EthernetFramesRxIn1) and GumboLib::GUMBO__Library::rx_route_to_mavlink(EthernetFramesRxIn1) implies
                NoSend(EthernetFramesRxOut1) and HasEvent(MavlinkFramesOut1) and
                GumboLib::GUMBO__Library::frame_matches_header_payload_pair(EthernetFramesRxIn1, MavlinkFramesOut1);
            guarantee hlr_15_rx1_drop_disallowed:
              HasEvent(EthernetFramesRxIn1) and not GumboLib::GUMBO__Library::rx_allow_outbound_frame(EthernetFramesRxIn1) implies
                NoSend(EthernetFramesRxOut1) and NoSend(MavlinkFramesOut1);
            guarantee hlr_17_rx1_no_input:
              not HasEvent(EthernetFramesRxIn1) implies NoSend(EthernetFramesRxOut1) and NoSend(MavlinkFramesOut1);

            guarantee hlr_05_rx2_copy_arp:
              HasEvent(EthernetFramesRxIn2) and GumboLib::GUMBO__Library::valid_arp(EthernetFramesRxIn2) implies
                HasEvent(EthernetFramesRxOut2) and EthernetFramesRxOut2 == EthernetFramesRxIn2 and NoSend(MavlinkFramesOut2);
            guarantee hlr_13_rx2_copy_allowed_udp:
              HasEvent(EthernetFramesRxIn2) and GumboLib::GUMBO__Library::rx_direct_udp_allowed(EthernetFramesRxIn2) implies
                HasEvent(EthernetFramesRxOut2) and EthernetFramesRxOut2 == EthernetFramesRxIn2 and NoSend(MavlinkFramesOut2);
            guarantee hlr_18_rx2_route_mavlink:
              HasEvent(EthernetFramesRxIn2) and GumboLib::GUMBO__Library::rx_route_to_mavlink(EthernetFramesRxIn2) implies
                NoSend(EthernetFramesRxOut2) and HasEvent(MavlinkFramesOut2) and
                GumboLib::GUMBO__Library::frame_matches_header_payload_pair(EthernetFramesRxIn2, MavlinkFramesOut2);
            guarantee hlr_15_rx2_drop_disallowed:
              HasEvent(EthernetFramesRxIn2) and not GumboLib::GUMBO__Library::rx_allow_outbound_frame(EthernetFramesRxIn2) implies
                NoSend(EthernetFramesRxOut2) and NoSend(MavlinkFramesOut2);
            guarantee hlr_17_rx2_no_input:
              not HasEvent(EthernetFramesRxIn2) implies NoSend(EthernetFramesRxOut2) and NoSend(MavlinkFramesOut2);

            guarantee hlr_05_rx3_copy_arp:
              HasEvent(EthernetFramesRxIn3) and GumboLib::GUMBO__Library::valid_arp(EthernetFramesRxIn3) implies
                HasEvent(EthernetFramesRxOut3) and EthernetFramesRxOut3 == EthernetFramesRxIn3 and NoSend(MavlinkFramesOut3);
            guarantee hlr_13_rx3_copy_allowed_udp:
              HasEvent(EthernetFramesRxIn3) and GumboLib::GUMBO__Library::rx_direct_udp_allowed(EthernetFramesRxIn3) implies
                HasEvent(EthernetFramesRxOut3) and EthernetFramesRxOut3 == EthernetFramesRxIn3 and NoSend(MavlinkFramesOut3);
            guarantee hlr_18_rx3_route_mavlink:
              HasEvent(EthernetFramesRxIn3) and GumboLib::GUMBO__Library::rx_route_to_mavlink(EthernetFramesRxIn3) implies
                NoSend(EthernetFramesRxOut3) and HasEvent(MavlinkFramesOut3) and
                GumboLib::GUMBO__Library::frame_matches_header_payload_pair(EthernetFramesRxIn3, MavlinkFramesOut3);
            guarantee hlr_15_rx3_drop_disallowed:
              HasEvent(EthernetFramesRxIn3) and not GumboLib::GUMBO__Library::rx_allow_outbound_frame(EthernetFramesRxIn3) implies
                NoSend(EthernetFramesRxOut3) and NoSend(MavlinkFramesOut3);
            guarantee hlr_17_rx3_no_input:
              not HasEvent(EthernetFramesRxIn3) implies NoSend(EthernetFramesRxOut3) and NoSend(MavlinkFramesOut3);
        }*/
    }

    part def MavlinkFirewall :> Thread {
        port MavlinkFramesIn0 : EventDataPort { in :>> type : HeaderPayloadPair; }
        port MavlinkFramesIn1 : EventDataPort { in :>> type : HeaderPayloadPair; }
        port MavlinkFramesIn2 : EventDataPort { in :>> type : HeaderPayloadPair; }
        port MavlinkFramesIn3 : EventDataPort { in :>> type : HeaderPayloadPair; }
        port EthernetFramesRxOut0 : EventDataPort { out :>> type : RawEthernetMessage; }
        port EthernetFramesRxOut1 : EventDataPort { out :>> type : RawEthernetMessage; }
        port EthernetFramesRxOut2 : EventDataPort { out :>> type : RawEthernetMessage; }
        port EthernetFramesRxOut3 : EventDataPort { out :>> type : RawEthernetMessage; }

        attribute :>> Dispatch_Protocol = Supported_Dispatch_Protocols::Periodic;
        attribute :>> Period = 1000[ms];
        attribute :>> Compute_Execution_Time = 300[ms] .. 300[ms];
        attribute :>> Stack_Size = 1048576[byte];
        attribute :>> Implementation_Language = Rust;

        language "GUMBO" /*{

        integration
            assume hlr_18_in0_is_valid_ipv4_udp_pair: GumboLib::GUMBO__Library::valid_ipv4_udp_header_payload_pair(MavlinkFramesIn0);
            assume hlr_18_in1_is_valid_ipv4_udp_pair: GumboLib::GUMBO__Library::valid_ipv4_udp_header_payload_pair(MavlinkFramesIn1);
            assume hlr_18_in2_is_valid_ipv4_udp_pair: GumboLib::GUMBO__Library::valid_ipv4_udp_header_payload_pair(MavlinkFramesIn2);
            assume hlr_18_in3_is_valid_ipv4_udp_pair: GumboLib::GUMBO__Library::valid_ipv4_udp_header_payload_pair(MavlinkFramesIn3);
            guarantee hlr_22_out0_is_ipv4_udp: GumboLib::GUMBO__Library::valid_ipv4_udp(EthernetFramesRxOut0);
            guarantee hlr_22_out1_is_ipv4_udp: GumboLib::GUMBO__Library::valid_ipv4_udp(EthernetFramesRxOut1);
            guarantee hlr_22_out2_is_ipv4_udp: GumboLib::GUMBO__Library::valid_ipv4_udp(EthernetFramesRxOut2);
            guarantee hlr_22_out3_is_ipv4_udp: GumboLib::GUMBO__Library::valid_ipv4_udp(EthernetFramesRxOut3);

        compute
            guarantee hlr_19_mav0_drop_flash_bootloader:
              HasEvent(MavlinkFramesIn0) and GumboLib::GUMBO__Library::mavlink_is_flash_bootloader_command(MavlinkFramesIn0) implies
                NoSend(EthernetFramesRxOut0);
            guarantee hlr_22_mav0_copy_allowed:
              HasEvent(MavlinkFramesIn0) and GumboLib::GUMBO__Library::mavlink_allowed(MavlinkFramesIn0) implies
                HasEvent(EthernetFramesRxOut0) and
                GumboLib::GUMBO__Library::header_payload_pair_reconstructs_frame(MavlinkFramesIn0, EthernetFramesRxOut0);
            guarantee hlr_22_mav0_drop_malformed:
              HasEvent(MavlinkFramesIn0) and not GumboLib::GUMBO__Library::mavlink_wellformed(MavlinkFramesIn0) implies
                NoSend(EthernetFramesRxOut0);
            guarantee hlr_21_mav0_no_input:
              not HasEvent(MavlinkFramesIn0) implies NoSend(EthernetFramesRxOut0);

            guarantee hlr_19_mav1_drop_flash_bootloader:
              HasEvent(MavlinkFramesIn1) and GumboLib::GUMBO__Library::mavlink_is_flash_bootloader_command(MavlinkFramesIn1) implies
                NoSend(EthernetFramesRxOut1);
            guarantee hlr_22_mav1_copy_allowed:
              HasEvent(MavlinkFramesIn1) and GumboLib::GUMBO__Library::mavlink_allowed(MavlinkFramesIn1) implies
                HasEvent(EthernetFramesRxOut1) and
                GumboLib::GUMBO__Library::header_payload_pair_reconstructs_frame(MavlinkFramesIn1, EthernetFramesRxOut1);
            guarantee hlr_22_mav1_drop_malformed:
              HasEvent(MavlinkFramesIn1) and not GumboLib::GUMBO__Library::mavlink_wellformed(MavlinkFramesIn1) implies
                NoSend(EthernetFramesRxOut1);
            guarantee hlr_21_mav1_no_input:
              not HasEvent(MavlinkFramesIn1) implies NoSend(EthernetFramesRxOut1);

            guarantee hlr_19_mav2_drop_flash_bootloader:
              HasEvent(MavlinkFramesIn2) and GumboLib::GUMBO__Library::mavlink_is_flash_bootloader_command(MavlinkFramesIn2) implies
                NoSend(EthernetFramesRxOut2);
            guarantee hlr_22_mav2_copy_allowed:
              HasEvent(MavlinkFramesIn2) and GumboLib::GUMBO__Library::mavlink_allowed(MavlinkFramesIn2) implies
                HasEvent(EthernetFramesRxOut2) and
                GumboLib::GUMBO__Library::header_payload_pair_reconstructs_frame(MavlinkFramesIn2, EthernetFramesRxOut2);
            guarantee hlr_22_mav2_drop_malformed:
              HasEvent(MavlinkFramesIn2) and not GumboLib::GUMBO__Library::mavlink_wellformed(MavlinkFramesIn2) implies
                NoSend(EthernetFramesRxOut2);
            guarantee hlr_21_mav2_no_input:
              not HasEvent(MavlinkFramesIn2) implies NoSend(EthernetFramesRxOut2);

            guarantee hlr_19_mav3_drop_flash_bootloader:
              HasEvent(MavlinkFramesIn3) and GumboLib::GUMBO__Library::mavlink_is_flash_bootloader_command(MavlinkFramesIn3) implies
                NoSend(EthernetFramesRxOut3);
            guarantee hlr_22_mav3_copy_allowed:
              HasEvent(MavlinkFramesIn3) and GumboLib::GUMBO__Library::mavlink_allowed(MavlinkFramesIn3) implies
                HasEvent(EthernetFramesRxOut3) and
                GumboLib::GUMBO__Library::header_payload_pair_reconstructs_frame(MavlinkFramesIn3, EthernetFramesRxOut3);
            guarantee hlr_22_mav3_drop_malformed:
              HasEvent(MavlinkFramesIn3) and not GumboLib::GUMBO__Library::mavlink_wellformed(MavlinkFramesIn3) implies
                NoSend(EthernetFramesRxOut3);
            guarantee hlr_21_mav3_no_input:
              not HasEvent(MavlinkFramesIn3) implies NoSend(EthernetFramesRxOut3);
        }*/
    }

    part def TxFirewall :> Thread {
        port EthernetFramesTxIn0 : EventDataPort { in :>> type : RawEthernetMessage; }
        port EthernetFramesTxIn1 : EventDataPort { in :>> type : RawEthernetMessage; }
        port EthernetFramesTxIn2 : EventDataPort { in :>> type : RawEthernetMessage; }
        port EthernetFramesTxIn3 : EventDataPort { in :>> type : RawEthernetMessage; }
        port EthernetFramesTxOut0 : EventDataPort { out :>> type : SizedEthernetMessage_Impl; }
        port EthernetFramesTxOut1 : EventDataPort { out :>> type : SizedEthernetMessage_Impl; }
        port EthernetFramesTxOut2 : EventDataPort { out :>> type : SizedEthernetMessage_Impl; }
        port EthernetFramesTxOut3 : EventDataPort { out :>> type : SizedEthernetMessage_Impl; }
    
        attribute :>> Dispatch_Protocol = Supported_Dispatch_Protocols::Periodic;
        attribute :>> Period = 1000 [ms];
        attribute :>> Compute_Execution_Time = 300[ms] .. 300[ms];
        attribute :>> Stack_Size = 1048576[byte];
        attribute :>> Implementation_Language = Rust;
        
        language "GUMBO" /*{
            
        compute
    
            guarantee hlr_07_tx0_can_send_valid_arp:
            ((HasEvent(EthernetFramesTxIn0) and GumboLib::GUMBO__Library::valid_arp(EthernetFramesTxIn0)) implies
                (HasEvent(EthernetFramesTxOut0) and (EthernetFramesTxIn0 == EthernetFramesTxOut0.amessage) and GumboLib::GUMBO__Library::valid_output_arp_size(EthernetFramesTxOut0)));
            guarantee hlr_12_tx0_can_send_valid_ipv4:
            ((HasEvent(EthernetFramesTxIn0) and GumboLib::GUMBO__Library::valid_ipv4(EthernetFramesTxIn0)) implies
                (HasEvent(EthernetFramesTxOut0) and (EthernetFramesTxIn0 == EthernetFramesTxOut0.amessage) and GumboLib::GUMBO__Library::valid_output_ipv4_size(EthernetFramesTxIn0, EthernetFramesTxOut0) ));
            guarantee hlr_14_tx0_disallow:
            (HasEvent(EthernetFramesTxIn0) and not GumboLib::GUMBO__Library::tx_allow_outbound_frame(EthernetFramesTxIn0)) implies
            (NoSend(EthernetFramesTxOut0));
            guarantee hlr_16_tx0_no_input:
            (HasEvent(EthernetFramesTxIn0) | NoSend(EthernetFramesTxOut0));
    
            guarantee hlr_07_tx1_can_send_valid_arp:
            ((HasEvent(EthernetFramesTxIn1) and GumboLib::GUMBO__Library::valid_arp(EthernetFramesTxIn1)) implies
                (HasEvent(EthernetFramesTxOut1) and (EthernetFramesTxIn1 == EthernetFramesTxOut1.amessage) and GumboLib::GUMBO__Library::valid_output_arp_size(EthernetFramesTxOut1) ));
            guarantee hlr_12_tx1_can_send_valid_ipv4:
            ((HasEvent(EthernetFramesTxIn1) and GumboLib::GUMBO__Library::valid_ipv4(EthernetFramesTxIn1)) implies
                (HasEvent(EthernetFramesTxOut1) and (EthernetFramesTxIn1 == EthernetFramesTxOut1.amessage) and GumboLib::GUMBO__Library::valid_output_ipv4_size(EthernetFramesTxIn1, EthernetFramesTxOut1) ));
            guarantee hlr_14_tx1_disallow:
            (HasEvent(EthernetFramesTxIn1) and not GumboLib::GUMBO__Library::tx_allow_outbound_frame(EthernetFramesTxIn1)) implies
            (NoSend(EthernetFramesTxOut1));
            guarantee hlr_16_tx1_no_input:
            (HasEvent(EthernetFramesTxIn1) | NoSend(EthernetFramesTxOut1));
    
            guarantee hlr_07_tx2_can_send_valid_arp:
            ((HasEvent(EthernetFramesTxIn2) and GumboLib::GUMBO__Library::valid_arp(EthernetFramesTxIn2)) implies
                (HasEvent(EthernetFramesTxOut2) and (EthernetFramesTxIn2 == EthernetFramesTxOut2.amessage) and GumboLib::GUMBO__Library::valid_output_arp_size(EthernetFramesTxOut2) ));
            guarantee hlr_12_tx2_can_send_valid_ipv4:
            ((HasEvent(EthernetFramesTxIn2) and GumboLib::GUMBO__Library::valid_ipv4(EthernetFramesTxIn2)) implies
                (HasEvent(EthernetFramesTxOut2) and (EthernetFramesTxIn2 == EthernetFramesTxOut2.amessage) and GumboLib::GUMBO__Library::valid_output_ipv4_size(EthernetFramesTxIn2, EthernetFramesTxOut2) ));
            guarantee hlr_14_tx2_disallow:
            (HasEvent(EthernetFramesTxIn2) and not GumboLib::GUMBO__Library::tx_allow_outbound_frame(EthernetFramesTxIn2)) implies
                (NoSend(EthernetFramesTxOut2));
            guarantee hlr_16_tx2_no_input:
            (HasEvent(EthernetFramesTxIn2) | NoSend(EthernetFramesTxOut2));
    
            guarantee hlr_07_tx3_can_send_valid_arp:
            ((HasEvent(EthernetFramesTxIn3) and GumboLib::GUMBO__Library::valid_arp(EthernetFramesTxIn3)) implies
                (HasEvent(EthernetFramesTxOut3) and (EthernetFramesTxIn3 == EthernetFramesTxOut3.amessage) and GumboLib::GUMBO__Library::valid_output_arp_size(EthernetFramesTxOut3) ));
            guarantee hlr_12_tx3_can_send_valid_ipv4:
            ((HasEvent(EthernetFramesTxIn3) and GumboLib::GUMBO__Library::valid_ipv4(EthernetFramesTxIn3)) implies
                (HasEvent(EthernetFramesTxOut3) and (EthernetFramesTxIn3 == EthernetFramesTxOut3.amessage) and GumboLib::GUMBO__Library::valid_output_ipv4_size(EthernetFramesTxIn3, EthernetFramesTxOut3) ));
            guarantee hlr_14_tx3_disallow:
            (HasEvent(EthernetFramesTxIn3) and not GumboLib::GUMBO__Library::tx_allow_outbound_frame(EthernetFramesTxIn3)) implies
                (NoSend(EthernetFramesTxOut3));
            guarantee hlr_16_tx3_no_input:
            (HasEvent(EthernetFramesTxIn3) | NoSend(EthernetFramesTxOut3));
                    
        }*/
    }

    part def ArduPilot :> Thread {
        port FirewallRx0 : EventDataPort { in :>> type : RawEthernetMessage; }
        port FirewallRx1 : EventDataPort { in :>> type : RawEthernetMessage; }
        port FirewallRx2 : EventDataPort { in :>> type : RawEthernetMessage; }
        port FirewallRx3 : EventDataPort { in :>> type : RawEthernetMessage; }
        port MavlinkFirewallRx0 : EventDataPort { in :>> type : RawEthernetMessage; }
        port MavlinkFirewallRx1 : EventDataPort { in :>> type : RawEthernetMessage; }
        port MavlinkFirewallRx2 : EventDataPort { in :>> type : RawEthernetMessage; }
        port MavlinkFirewallRx3 : EventDataPort { in :>> type : RawEthernetMessage; }
        port EthernetFramesTx0 : EventDataPort { out :>> type : RawEthernetMessage; }
        port EthernetFramesTx1 : EventDataPort { out :>> type : RawEthernetMessage; }
        port EthernetFramesTx2 : EventDataPort { out :>> type : RawEthernetMessage; }
        port EthernetFramesTx3 : EventDataPort { out :>> type : RawEthernetMessage; }
    
        attribute :>> Dispatch_Protocol = Supported_Dispatch_Protocols::Periodic;
        attribute :>> Period = 1000 [ms]; 
        attribute :>> Compute_Execution_Time = 600[ms] .. 600 [ms];
        attribute :>> Stack_Size = 1048576[byte];

        attribute :>> SMC = true;

        language "GUMBO" /*{
        integration
            assume hlr_22_mav0_is_ipv4_udp: GumboLib::GUMBO__Library::valid_ipv4_udp(MavlinkFirewallRx0);
            assume hlr_22_mav1_is_ipv4_udp: GumboLib::GUMBO__Library::valid_ipv4_udp(MavlinkFirewallRx1);
            assume hlr_22_mav2_is_ipv4_udp: GumboLib::GUMBO__Library::valid_ipv4_udp(MavlinkFirewallRx2);
            assume hlr_22_mav3_is_ipv4_udp: GumboLib::GUMBO__Library::valid_ipv4_udp(MavlinkFirewallRx3);
        }*/
    }
}
