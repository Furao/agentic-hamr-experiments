// This file will not be overwritten if HAMR codegen is rerun

use data::*;
use crate::bridge::client_2_client_2_thread_api::*;
use vstd::prelude::*;

#[cfg(test)]
pub static LAST_LOGGED_VALUE: std::sync::Mutex<Option<u64>> =
  std::sync::Mutex::new(None);

verus! {

  pub struct client_2_client_2_thread {
    // BEGIN MARKER STATE VARS
    pub last_received: u64,
    // END MARKER STATE VARS
    pub destination_index: u8,
    pub payload_counter: u64,
  }

  impl client_2_client_2_thread {
    pub fn new() -> Self
    {
      Self {
        // BEGIN MARKER STATE VAR INIT
        last_received: 0,
        // END MARKER STATE VAR INIT
        destination_index: 3u8,
        payload_counter: 3u64,
      }
    }

    pub fn initialize<API: client_2_client_2_thread_Put_Api> (
      &mut self,
      api: &mut client_2_client_2_thread_Application_Api<API>)
      ensures
        // BEGIN MARKER INITIALIZATION ENSURES
        // guarantee CLIENT_REQ_003_Init_Last_Received
        self.last_received == 0u64,
        // END MARKER INITIALIZATION ENSURES
    {
      self.last_received = 0u64;
      self.destination_index = 3u8;
      self.payload_counter = 3u64;
    }

    pub fn timeTriggered<API: client_2_client_2_thread_Full_Api> (
      &mut self,
      api: &mut client_2_client_2_thread_Application_Api<API>)
      requires
        // BEGIN MARKER TIME TRIGGERED REQUIRES
        // assume AADL_Requirement
        //   All outgoing event ports must be empty
        old(api).tx.is_none(),
        // END MARKER TIME TRIGGERED REQUIRES
      ensures
        // BEGIN MARKER TIME TRIGGERED ENSURES
        // guarantee CLIENT_REQ_002_Send_One_Message
        api.tx.is_some(),
        // guarantee CLIENT_REQ_002_Destination_Set
        validDestination(api.tx.unwrap().destination),
        // guarantee CLIENT_REQ_003_Latch_Received_Value
        api.rx.is_some() ==>
          (self.last_received == api.rx.unwrap()),
        // guarantee CLIENT_REQ_004_No_Input_Preserves_Latch
        !(api.rx.is_some()) ==>
          (self.last_received == old(self).last_received),
        // END MARKER TIME TRIGGERED ENSURES
    {
      let received = api.get_rx();
      if received.is_some() {
        let value = received.unwrap();
        self.last_received = value;
        log_received(value);
      }

      let destination_pair = next_destination(self.destination_index);
      self.destination_index = destination_pair.1;
      let payload_pair = next_payload(self.payload_counter);
      self.payload_counter = payload_pair.1;
      api.put_tx(StarRouter_Data_Model::Message {
        destination: destination_pair.0,
        payload: payload_pair.0,
      });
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

  #[verifier::external_body]
  pub fn log_received(value: u64)
  {
    log::info!("Client 2: received value={0}", value);
    #[cfg(test)]
    {
      *LAST_LOGGED_VALUE.lock().unwrap_or_else(|e| e.into_inner()) = Some(value);
    }
  }

  pub fn next_destination(index: u8) -> (result: (u8, u8))
    ensures validDestination(result.0)
  {
    if index == 0u8 { (0u8, 1u8) }
    else if index == 1u8 { (1u8, 2u8) }
    else if index == 2u8 { (2u8, 3u8) }
    else if index == 3u8 { (3u8, 4u8) }
    else { (255u8, 0u8) }
  }

  pub fn next_payload(value: u64) -> (result: (u64, u64))
  {
    if value == u64::MAX { (value, 0u64) }
    else { (value, value + 1u64) }
  }

  // BEGIN MARKER GUMBO METHODS
  pub open spec fn validDestination(d: u8) -> bool
  {
    (d <= 8u8) ||
      (d == 255u8)
  }
  // END MARKER GUMBO METHODS

}
