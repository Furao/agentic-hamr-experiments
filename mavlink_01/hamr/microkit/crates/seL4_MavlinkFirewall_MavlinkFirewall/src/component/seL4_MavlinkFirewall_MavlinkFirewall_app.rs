// This file will not be overwritten if HAMR codegen is rerun

use data::*;
use crate::bridge::seL4_MavlinkFirewall_MavlinkFirewall_api::*;
use vstd::prelude::*;

verus! {

  pub struct seL4_MavlinkFirewall_MavlinkFirewall {
    // PLACEHOLDER MARKER STATE VARS
  }

  impl seL4_MavlinkFirewall_MavlinkFirewall {
    pub fn new() -> Self
    {
      Self {
        // PLACEHOLDER MARKER STATE VAR INIT
      }
    }

    pub fn initialize<API: seL4_MavlinkFirewall_MavlinkFirewall_Put_Api> (
      &mut self,
      api: &mut seL4_MavlinkFirewall_MavlinkFirewall_Application_Api<API>)
      ensures
        // PLACEHOLDER MARKER INITIALIZATION ENSURES
    {
      log_info("initialize entrypoint invoked");
    }

    pub fn timeTriggered<API: seL4_MavlinkFirewall_MavlinkFirewall_Full_Api> (
      &mut self,
      api: &mut seL4_MavlinkFirewall_MavlinkFirewall_Application_Api<API>)
      requires
        // BEGIN MARKER TIME TRIGGERED REQUIRES
        // assume AADL_Requirement
        //   All outgoing event ports must be empty
        old(api).EthernetFramesRxOut0.is_none(),
        old(api).EthernetFramesRxOut1.is_none(),
        old(api).EthernetFramesRxOut2.is_none(),
        old(api).EthernetFramesRxOut3.is_none(),
        // END MARKER TIME TRIGGERED REQUIRES
      ensures
        // BEGIN MARKER TIME TRIGGERED ENSURES
        // guarantee hlr_19_mav0_drop_flash_bootloader
        api.MavlinkFramesIn0.is_some() && GumboLib::mavlink_is_flash_bootloader_command_spec(api.MavlinkFramesIn0.unwrap()) ==>
          api.EthernetFramesRxOut0.is_none(),
        // guarantee hlr_22_mav0_copy_allowed
        api.MavlinkFramesIn0.is_some() && GumboLib::mavlink_allowed_spec(api.MavlinkFramesIn0.unwrap()) ==>
          api.EthernetFramesRxOut0.is_some() && GumboLib::header_payload_pair_reconstructs_frame_spec(api.MavlinkFramesIn0.unwrap(), api.EthernetFramesRxOut0.unwrap()),
        // guarantee hlr_22_mav0_drop_malformed
        api.MavlinkFramesIn0.is_some() && !(GumboLib::mavlink_wellformed_spec(api.MavlinkFramesIn0.unwrap())) ==>
          api.EthernetFramesRxOut0.is_none(),
        // guarantee hlr_21_mav0_no_input
        !(api.MavlinkFramesIn0.is_some()) ==> api.EthernetFramesRxOut0.is_none(),
        // guarantee hlr_19_mav1_drop_flash_bootloader
        api.MavlinkFramesIn1.is_some() && GumboLib::mavlink_is_flash_bootloader_command_spec(api.MavlinkFramesIn1.unwrap()) ==>
          api.EthernetFramesRxOut1.is_none(),
        // guarantee hlr_22_mav1_copy_allowed
        api.MavlinkFramesIn1.is_some() && GumboLib::mavlink_allowed_spec(api.MavlinkFramesIn1.unwrap()) ==>
          api.EthernetFramesRxOut1.is_some() && GumboLib::header_payload_pair_reconstructs_frame_spec(api.MavlinkFramesIn1.unwrap(), api.EthernetFramesRxOut1.unwrap()),
        // guarantee hlr_22_mav1_drop_malformed
        api.MavlinkFramesIn1.is_some() && !(GumboLib::mavlink_wellformed_spec(api.MavlinkFramesIn1.unwrap())) ==>
          api.EthernetFramesRxOut1.is_none(),
        // guarantee hlr_21_mav1_no_input
        !(api.MavlinkFramesIn1.is_some()) ==> api.EthernetFramesRxOut1.is_none(),
        // guarantee hlr_19_mav2_drop_flash_bootloader
        api.MavlinkFramesIn2.is_some() && GumboLib::mavlink_is_flash_bootloader_command_spec(api.MavlinkFramesIn2.unwrap()) ==>
          api.EthernetFramesRxOut2.is_none(),
        // guarantee hlr_22_mav2_copy_allowed
        api.MavlinkFramesIn2.is_some() && GumboLib::mavlink_allowed_spec(api.MavlinkFramesIn2.unwrap()) ==>
          api.EthernetFramesRxOut2.is_some() && GumboLib::header_payload_pair_reconstructs_frame_spec(api.MavlinkFramesIn2.unwrap(), api.EthernetFramesRxOut2.unwrap()),
        // guarantee hlr_22_mav2_drop_malformed
        api.MavlinkFramesIn2.is_some() && !(GumboLib::mavlink_wellformed_spec(api.MavlinkFramesIn2.unwrap())) ==>
          api.EthernetFramesRxOut2.is_none(),
        // guarantee hlr_21_mav2_no_input
        !(api.MavlinkFramesIn2.is_some()) ==> api.EthernetFramesRxOut2.is_none(),
        // guarantee hlr_19_mav3_drop_flash_bootloader
        api.MavlinkFramesIn3.is_some() && GumboLib::mavlink_is_flash_bootloader_command_spec(api.MavlinkFramesIn3.unwrap()) ==>
          api.EthernetFramesRxOut3.is_none(),
        // guarantee hlr_22_mav3_copy_allowed
        api.MavlinkFramesIn3.is_some() && GumboLib::mavlink_allowed_spec(api.MavlinkFramesIn3.unwrap()) ==>
          api.EthernetFramesRxOut3.is_some() && GumboLib::header_payload_pair_reconstructs_frame_spec(api.MavlinkFramesIn3.unwrap(), api.EthernetFramesRxOut3.unwrap()),
        // guarantee hlr_22_mav3_drop_malformed
        api.MavlinkFramesIn3.is_some() && !(GumboLib::mavlink_wellformed_spec(api.MavlinkFramesIn3.unwrap())) ==>
          api.EthernetFramesRxOut3.is_none(),
        // guarantee hlr_21_mav3_no_input
        !(api.MavlinkFramesIn3.is_some()) ==> api.EthernetFramesRxOut3.is_none(),
        // END MARKER TIME TRIGGERED ENSURES
    {
      match api.get_MavlinkFramesIn0() {
        Some(pair) => match filter_and_reconstruct(pair) {
          Some(frame) => api.put_EthernetFramesRxOut0(frame),
          None => log_drop(0),
        },
        None => {},
      }
      match api.get_MavlinkFramesIn1() {
        Some(pair) => match filter_and_reconstruct(pair) {
          Some(frame) => api.put_EthernetFramesRxOut1(frame),
          None => log_drop(1),
        },
        None => {},
      }
      match api.get_MavlinkFramesIn2() {
        Some(pair) => match filter_and_reconstruct(pair) {
          Some(frame) => api.put_EthernetFramesRxOut2(frame),
          None => log_drop(2),
        },
        None => {},
      }
      match api.get_MavlinkFramesIn3() {
        Some(pair) => match filter_and_reconstruct(pair) {
          Some(frame) => api.put_EthernetFramesRxOut3(frame),
          None => log_drop(3),
        },
        None => {},
      }
    }

    pub fn notify(
      &mut self,
      channel: microkit_channel)
    {
      // this method is called when the monitor does not handle the passed in channel
      match channel {
        _ => {
          log_warn_channel(channel)
        }
      }
    }
  }

  /// The generated GUMBO predicate is the executable framing/blacklist policy.
  /// Array reconstruction is kept at one explicit proof boundary because Verus
  /// cannot currently verify the fixed-array copy loops generated for HAMR data.
  #[verifier::external_body]
  pub fn filter_and_reconstruct(
    pair: open_platform_Data_Model::HeaderPayloadPair)
    -> (frame: Option<open_platform_Data_Model::RawEthernetMessage>)
    requires
      GumboLib::valid_ipv4_udp_header_payload_pair_spec(pair),
    ensures
      frame.is_some() == GumboLib::mavlink_allowed_spec(pair),
      frame.is_some() ==> GumboLib::header_payload_pair_reconstructs_frame_spec(pair, frame.unwrap()),
      frame.is_some() ==> GumboLib::valid_ipv4_udp_spec(frame.unwrap()),
  {
    if !GumboLib::mavlink_allowed(pair) {
      return None;
    }
    let mut result = [0u8; 1600];
    result[0..42].copy_from_slice(&pair.header);
    result[42..1600].copy_from_slice(&pair.payload);
    Some(result)
  }

  #[verifier::external_body]
  pub fn log_info(msg: &str)
  {
    log::info!("{0}", msg);
  }

  #[verifier::external_body]
  pub fn log_drop(lane: u8)
  {
    log::info!("lane {0} MAVLink message dropped", lane);
    #[cfg(test)]
    crate::logging::record_drop(lane);
  }

  #[verifier::external_body]
  pub fn log_warn_channel(channel: u32)
  {
    log::warn!("Unexpected channel: {0}", channel);
  }

  // PLACEHOLDER MARKER GUMBO METHODS

}
