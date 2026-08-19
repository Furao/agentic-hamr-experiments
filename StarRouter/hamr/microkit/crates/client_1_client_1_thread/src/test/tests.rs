// This file will not be overwritten if HAMR codegen is rerun

mod tests {
  // NOTE: need to run tests sequentially to prevent race conditions
  //       on the app and the testing apis which are static
  use serial_test::serial;

  use crate::test::util::*;
  use data::*;

  #[test]
  #[serial]
  fn test_initialization() {
    crate::client_1_client_1_thread_initialize();
  }

  #[test]
  #[serial]
  fn test_compute() {
    crate::client_1_client_1_thread_initialize();
    crate::client_1_client_1_thread_timeTriggered();
  }

  #[test]
  #[serial]
  fn test_generated_messages_vary() {
    crate::client_1_client_1_thread_initialize();
    let mut messages = Vec::new();
    for _ in 0..6 {
      crate::client_1_client_1_thread_timeTriggered();
      messages.push(test_apis::get_tx().expect("client must send every dispatch"));
    }
    assert!(messages.windows(2).any(|pair| pair[0].destination != pair[1].destination));
    assert!(messages.windows(2).any(|pair| pair[0].payload != pair[1].payload));
    assert!(messages.iter().all(|m| m.destination <= 3 || m.destination == 255));
  }

  #[test]
  #[serial]
  fn test_received_value_is_latched_and_logged() {
    crate::client_1_client_1_thread_initialize();
    *crate::component::client_1_client_1_thread_app::LAST_LOGGED_VALUE
      .lock().unwrap_or_else(|e| e.into_inner()) = None;
    test_apis::put_rx(Some(0x5a5au64));
    crate::client_1_client_1_thread_timeTriggered();
    assert_eq!(test_apis::get_last_received(), 0x5a5au64);
    assert_eq!(
      *crate::component::client_1_client_1_thread_app::LAST_LOGGED_VALUE
        .lock().unwrap_or_else(|e| e.into_inner()),
      Some(0x5a5au64));
  }
}

mod GUMBOX_tests {
  use serial_test::serial;
  use proptest::prelude::*;

  use crate::test::util::*;
  use crate::testInitializeCB_macro;
  use crate::testComputeCB_macro;
    use crate::testComputeCBwGSV_macro;

  // number of valid (i.e., non-rejected) test cases that must be executed for the compute method.
  const numValidComputeTestCases: u32 = 100;

  // how many total test cases (valid + rejected) that may be attempted.
  //   0 means all inputs must satisfy the precondition (if present),
  //   5 means at most 5 rejected inputs are allowed per valid test case
  const computeRejectRatio: u32 = 5;

  const verbosity: u32 = 2;

  testInitializeCB_macro! {
    prop_testInitializeCB_macro, // test name
    config: ProptestConfig { // proptest configuration, built by overriding fields from default config
      cases: numValidComputeTestCases,
      max_global_rejects: numValidComputeTestCases * computeRejectRatio,
      verbose: verbosity,
      ..ProptestConfig::default()
    }
  }

  testComputeCB_macro! {
    prop_testComputeCB_macro, // test name
    config: ProptestConfig { // proptest configuration, built by overriding fields from default config
      cases: numValidComputeTestCases,
      max_global_rejects: numValidComputeTestCases * computeRejectRatio,
      verbose: verbosity,
      ..ProptestConfig::default()
    },
    // strategies for generating each component input
    api_rx: generators::option_strategy_default(generators::u64_strategy_default())
  }

  testComputeCBwGSV_macro! {
    prop_testComputeCBwGSV_macro, // test name
    config: ProptestConfig { // proptest configuration, built by overriding fields from default config
      cases: numValidComputeTestCases,
      max_global_rejects: numValidComputeTestCases * computeRejectRatio,
      verbose: verbosity,
      ..ProptestConfig::default()
    },
    // strategies for generating each component input
    In_last_received: generators::u64_strategy_default(),
    api_rx: generators::option_strategy_default(generators::u64_strategy_default())
  }
}
