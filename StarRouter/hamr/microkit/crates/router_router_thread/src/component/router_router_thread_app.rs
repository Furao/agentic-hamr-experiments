// This file will not be overwritten if HAMR codegen is rerun

use data::*;
use crate::bridge::router_router_thread_api::*;
use vstd::prelude::*;

verus! {

  pub struct router_router_thread {
    // PLACEHOLDER MARKER STATE VARS
  }

  impl router_router_thread {
    pub fn new() -> Self
    {
      Self {
        // PLACEHOLDER MARKER STATE VAR INIT
      }
    }

    pub fn initialize<API: router_router_thread_Put_Api> (
      &mut self,
      api: &mut router_router_thread_Application_Api<API>)
      ensures
        // PLACEHOLDER MARKER INITIALIZATION ENSURES
    {
      log_info("initialize entrypoint invoked");
    }

    pub fn timeTriggered<API: router_router_thread_Full_Api> (
      &mut self,
      api: &mut router_router_thread_Application_Api<API>)
      requires
        // BEGIN MARKER TIME TRIGGERED REQUIRES
        // assume AADL_Requirement
        //   All outgoing event ports must be empty
        old(api).to_client_0.is_none(),
        old(api).to_client_1.is_none(),
        old(api).to_client_2.is_none(),
        old(api).to_client_3.is_none(),
        // END MARKER TIME TRIGGERED REQUIRES
      ensures
        // BEGIN MARKER TIME TRIGGERED ENSURES
        // guarantee ROUTER_REQ_006_To_0_From_3
        api.from_client_3.is_some() && routesTo(api.from_client_3.unwrap(), 0u8) ==>
          api.to_client_0.is_some() &&
            (api.to_client_0.unwrap() == payloadOf(api.from_client_3.unwrap())),
        // guarantee ROUTER_REQ_006_To_0_From_2
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 0u8))) &&
          api.from_client_2.is_some() &&
          routesTo(api.from_client_2.unwrap(), 0u8) ==>
          api.to_client_0.is_some() &&
            (api.to_client_0.unwrap() == payloadOf(api.from_client_2.unwrap())),
        // guarantee ROUTER_REQ_006_To_0_From_1
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 0u8))) &&
          (!(api.from_client_2.is_some()) || !(routesTo(api.from_client_2.unwrap(), 0u8))) &&
          api.from_client_1.is_some() &&
          routesTo(api.from_client_1.unwrap(), 0u8) ==>
          api.to_client_0.is_some() &&
            (api.to_client_0.unwrap() == payloadOf(api.from_client_1.unwrap())),
        // guarantee ROUTER_REQ_006_To_0_From_0
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 0u8))) &&
          (!(api.from_client_2.is_some()) || !(routesTo(api.from_client_2.unwrap(), 0u8))) &&
          (!(api.from_client_1.is_some()) || !(routesTo(api.from_client_1.unwrap(), 0u8))) &&
          api.from_client_0.is_some() &&
          routesTo(api.from_client_0.unwrap(), 0u8) ==>
          api.to_client_0.is_some() &&
            (api.to_client_0.unwrap() == payloadOf(api.from_client_0.unwrap())),
        // guarantee ROUTER_REQ_008_No_Candidate_To_0
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 0u8))) &&
          (!(api.from_client_2.is_some()) || !(routesTo(api.from_client_2.unwrap(), 0u8))) &&
          (!(api.from_client_1.is_some()) || !(routesTo(api.from_client_1.unwrap(), 0u8))) &&
          (!(api.from_client_0.is_some()) || !(routesTo(api.from_client_0.unwrap(), 0u8))) ==>
          api.to_client_0.is_none(),
        // guarantee ROUTER_REQ_006_To_1_From_3
        api.from_client_3.is_some() && routesTo(api.from_client_3.unwrap(), 1u8) ==>
          api.to_client_1.is_some() &&
            (api.to_client_1.unwrap() == payloadOf(api.from_client_3.unwrap())),
        // guarantee ROUTER_REQ_006_To_1_From_2
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 1u8))) &&
          api.from_client_2.is_some() &&
          routesTo(api.from_client_2.unwrap(), 1u8) ==>
          api.to_client_1.is_some() &&
            (api.to_client_1.unwrap() == payloadOf(api.from_client_2.unwrap())),
        // guarantee ROUTER_REQ_006_To_1_From_1
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 1u8))) &&
          (!(api.from_client_2.is_some()) || !(routesTo(api.from_client_2.unwrap(), 1u8))) &&
          api.from_client_1.is_some() &&
          routesTo(api.from_client_1.unwrap(), 1u8) ==>
          api.to_client_1.is_some() &&
            (api.to_client_1.unwrap() == payloadOf(api.from_client_1.unwrap())),
        // guarantee ROUTER_REQ_006_To_1_From_0
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 1u8))) &&
          (!(api.from_client_2.is_some()) || !(routesTo(api.from_client_2.unwrap(), 1u8))) &&
          (!(api.from_client_1.is_some()) || !(routesTo(api.from_client_1.unwrap(), 1u8))) &&
          api.from_client_0.is_some() &&
          routesTo(api.from_client_0.unwrap(), 1u8) ==>
          api.to_client_1.is_some() &&
            (api.to_client_1.unwrap() == payloadOf(api.from_client_0.unwrap())),
        // guarantee ROUTER_REQ_008_No_Candidate_To_1
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 1u8))) &&
          (!(api.from_client_2.is_some()) || !(routesTo(api.from_client_2.unwrap(), 1u8))) &&
          (!(api.from_client_1.is_some()) || !(routesTo(api.from_client_1.unwrap(), 1u8))) &&
          (!(api.from_client_0.is_some()) || !(routesTo(api.from_client_0.unwrap(), 1u8))) ==>
          api.to_client_1.is_none(),
        // guarantee ROUTER_REQ_006_To_2_From_3
        api.from_client_3.is_some() && routesTo(api.from_client_3.unwrap(), 2u8) ==>
          api.to_client_2.is_some() &&
            (api.to_client_2.unwrap() == payloadOf(api.from_client_3.unwrap())),
        // guarantee ROUTER_REQ_006_To_2_From_2
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 2u8))) &&
          api.from_client_2.is_some() &&
          routesTo(api.from_client_2.unwrap(), 2u8) ==>
          api.to_client_2.is_some() &&
            (api.to_client_2.unwrap() == payloadOf(api.from_client_2.unwrap())),
        // guarantee ROUTER_REQ_006_To_2_From_1
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 2u8))) &&
          (!(api.from_client_2.is_some()) || !(routesTo(api.from_client_2.unwrap(), 2u8))) &&
          api.from_client_1.is_some() &&
          routesTo(api.from_client_1.unwrap(), 2u8) ==>
          api.to_client_2.is_some() &&
            (api.to_client_2.unwrap() == payloadOf(api.from_client_1.unwrap())),
        // guarantee ROUTER_REQ_006_To_2_From_0
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 2u8))) &&
          (!(api.from_client_2.is_some()) || !(routesTo(api.from_client_2.unwrap(), 2u8))) &&
          (!(api.from_client_1.is_some()) || !(routesTo(api.from_client_1.unwrap(), 2u8))) &&
          api.from_client_0.is_some() &&
          routesTo(api.from_client_0.unwrap(), 2u8) ==>
          api.to_client_2.is_some() &&
            (api.to_client_2.unwrap() == payloadOf(api.from_client_0.unwrap())),
        // guarantee ROUTER_REQ_008_No_Candidate_To_2
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 2u8))) &&
          (!(api.from_client_2.is_some()) || !(routesTo(api.from_client_2.unwrap(), 2u8))) &&
          (!(api.from_client_1.is_some()) || !(routesTo(api.from_client_1.unwrap(), 2u8))) &&
          (!(api.from_client_0.is_some()) || !(routesTo(api.from_client_0.unwrap(), 2u8))) ==>
          api.to_client_2.is_none(),
        // guarantee ROUTER_REQ_006_To_3_From_3
        api.from_client_3.is_some() && routesTo(api.from_client_3.unwrap(), 3u8) ==>
          api.to_client_3.is_some() &&
            (api.to_client_3.unwrap() == payloadOf(api.from_client_3.unwrap())),
        // guarantee ROUTER_REQ_006_To_3_From_2
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 3u8))) &&
          api.from_client_2.is_some() &&
          routesTo(api.from_client_2.unwrap(), 3u8) ==>
          api.to_client_3.is_some() &&
            (api.to_client_3.unwrap() == payloadOf(api.from_client_2.unwrap())),
        // guarantee ROUTER_REQ_006_To_3_From_1
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 3u8))) &&
          (!(api.from_client_2.is_some()) || !(routesTo(api.from_client_2.unwrap(), 3u8))) &&
          api.from_client_1.is_some() &&
          routesTo(api.from_client_1.unwrap(), 3u8) ==>
          api.to_client_3.is_some() &&
            (api.to_client_3.unwrap() == payloadOf(api.from_client_1.unwrap())),
        // guarantee ROUTER_REQ_006_To_3_From_0
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 3u8))) &&
          (!(api.from_client_2.is_some()) || !(routesTo(api.from_client_2.unwrap(), 3u8))) &&
          (!(api.from_client_1.is_some()) || !(routesTo(api.from_client_1.unwrap(), 3u8))) &&
          api.from_client_0.is_some() &&
          routesTo(api.from_client_0.unwrap(), 3u8) ==>
          api.to_client_3.is_some() &&
            (api.to_client_3.unwrap() == payloadOf(api.from_client_0.unwrap())),
        // guarantee ROUTER_REQ_008_No_Candidate_To_3
        (!(api.from_client_3.is_some()) || !(routesTo(api.from_client_3.unwrap(), 3u8))) &&
          (!(api.from_client_2.is_some()) || !(routesTo(api.from_client_2.unwrap(), 3u8))) &&
          (!(api.from_client_1.is_some()) || !(routesTo(api.from_client_1.unwrap(), 3u8))) &&
          (!(api.from_client_0.is_some()) || !(routesTo(api.from_client_0.unwrap(), 3u8))) ==>
          api.to_client_3.is_none(),
        // END MARKER TIME TRIGGERED ENSURES
    {
      let from_client_0 = api.get_from_client_0();
      let from_client_1 = api.get_from_client_1();
      let from_client_2 = api.get_from_client_2();
      let from_client_3 = api.get_from_client_3();

      let to_client_0 = select_payload(
        from_client_0, from_client_1, from_client_2, from_client_3, 0u8);
      let to_client_1 = select_payload(
        from_client_0, from_client_1, from_client_2, from_client_3, 1u8);
      let to_client_2 = select_payload(
        from_client_0, from_client_1, from_client_2, from_client_3, 2u8);
      let to_client_3 = select_payload(
        from_client_0, from_client_1, from_client_2, from_client_3, 3u8);

      if to_client_0.is_some() { api.put_to_client_0(to_client_0.unwrap()); }
      if to_client_1.is_some() { api.put_to_client_1(to_client_1.unwrap()); }
      if to_client_2.is_some() { api.put_to_client_2(to_client_2.unwrap()); }
      if to_client_3.is_some() { api.put_to_client_3(to_client_3.unwrap()); }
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

  #[verifier::external_body]
  pub fn log_info(msg: &str)
  {
    log::info!("{0}", msg);
  }

  #[verifier::external_body]
  pub fn log_warn_channel(channel: u32)
  {
    log::warn!("Unexpected channel: {0}", channel);
  }

  pub fn select_payload(
    from_client_0: Option<StarRouter_Data_Model::Message>,
    from_client_1: Option<StarRouter_Data_Model::Message>,
    from_client_2: Option<StarRouter_Data_Model::Message>,
    from_client_3: Option<StarRouter_Data_Model::Message>,
    destination: u8) -> (result: Option<u64>)
    ensures
      from_client_3.is_some() && routesTo(from_client_3.unwrap(), destination) ==>
        result == Some(payloadOf(from_client_3.unwrap())),
      (!from_client_3.is_some() || !routesTo(from_client_3.unwrap(), destination)) &&
        from_client_2.is_some() && routesTo(from_client_2.unwrap(), destination) ==>
        result == Some(payloadOf(from_client_2.unwrap())),
      (!from_client_3.is_some() || !routesTo(from_client_3.unwrap(), destination)) &&
        (!from_client_2.is_some() || !routesTo(from_client_2.unwrap(), destination)) &&
        from_client_1.is_some() && routesTo(from_client_1.unwrap(), destination) ==>
        result == Some(payloadOf(from_client_1.unwrap())),
      (!from_client_3.is_some() || !routesTo(from_client_3.unwrap(), destination)) &&
        (!from_client_2.is_some() || !routesTo(from_client_2.unwrap(), destination)) &&
        (!from_client_1.is_some() || !routesTo(from_client_1.unwrap(), destination)) &&
        from_client_0.is_some() && routesTo(from_client_0.unwrap(), destination) ==>
        result == Some(payloadOf(from_client_0.unwrap())),
      (!from_client_3.is_some() || !routesTo(from_client_3.unwrap(), destination)) &&
        (!from_client_2.is_some() || !routesTo(from_client_2.unwrap(), destination)) &&
        (!from_client_1.is_some() || !routesTo(from_client_1.unwrap(), destination)) &&
        (!from_client_0.is_some() || !routesTo(from_client_0.unwrap(), destination)) ==>
        result.is_none(),
  {
    if from_client_3.is_some() {
      let m = from_client_3.unwrap();
      if m.destination == destination || m.destination == 255u8 {
        return Some(m.payload);
      }
    }
    if from_client_2.is_some() {
      let m = from_client_2.unwrap();
      if m.destination == destination || m.destination == 255u8 {
        return Some(m.payload);
      }
    }
    if from_client_1.is_some() {
      let m = from_client_1.unwrap();
      if m.destination == destination || m.destination == 255u8 {
        return Some(m.payload);
      }
    }
    if from_client_0.is_some() {
      let m = from_client_0.unwrap();
      if m.destination == destination || m.destination == 255u8 {
        return Some(m.payload);
      }
    }
    None
  }

  // BEGIN MARKER GUMBO METHODS
  pub open spec fn routesTo(
    m: StarRouter_Data_Model::Message,
    d: u8) -> bool
  {
    (m.destination == d) ||
      (m.destination == 255u8)
  }

  pub open spec fn payloadOf(m: StarRouter_Data_Model::Message) -> u64
  {
    m.payload
  }
  // END MARKER GUMBO METHODS

}
