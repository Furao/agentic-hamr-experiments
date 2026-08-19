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
    crate::router_router_thread_initialize();
  }

  #[test]
  #[serial]
  fn test_compute() {
    crate::router_router_thread_initialize();
    crate::router_router_thread_timeTriggered();
  }

  fn message(destination: u8, payload: u64) -> StarRouter_Data_Model::Message {
    StarRouter_Data_Model::Message { destination, payload }
  }

  #[test]
  #[serial]
  fn test_unicast_routes_only_to_destination() {
    crate::router_router_thread_initialize();
    test_apis::put_from_client_0(Some(message(2, 20)));
    crate::router_router_thread_timeTriggered();
    assert_eq!(test_apis::get_to_client_0(), None);
    assert_eq!(test_apis::get_to_client_1(), None);
    assert_eq!(test_apis::get_to_client_2(), Some(20));
    assert_eq!(test_apis::get_to_client_3(), None);
  }

  #[test]
  #[serial]
  fn test_broadcast_routes_to_every_destination() {
    crate::router_router_thread_initialize();
    test_apis::put_from_client_1(Some(message(255, 71)));
    crate::router_router_thread_timeTriggered();
    assert_eq!(test_apis::get_to_client_0(), Some(71));
    assert_eq!(test_apis::get_to_client_1(), Some(71));
    assert_eq!(test_apis::get_to_client_2(), Some(71));
    assert_eq!(test_apis::get_to_client_3(), Some(71));
  }

  #[test]
  #[serial]
  fn test_invalid_destination_is_silently_dropped() {
    crate::router_router_thread_initialize();
    test_apis::put_from_client_2(Some(message(9, 90)));
    crate::router_router_thread_timeTriggered();
    assert_eq!(test_apis::get_to_client_0(), None);
    assert_eq!(test_apis::get_to_client_1(), None);
    assert_eq!(test_apis::get_to_client_2(), None);
    assert_eq!(test_apis::get_to_client_3(), None);
  }

  #[test]
  #[serial]
  fn test_no_input_produces_no_output() {
    crate::router_router_thread_initialize();
    crate::router_router_thread_timeTriggered();
    assert_eq!(test_apis::get_to_client_0(), None);
    assert_eq!(test_apis::get_to_client_1(), None);
    assert_eq!(test_apis::get_to_client_2(), None);
    assert_eq!(test_apis::get_to_client_3(), None);
  }

  #[test]
  #[serial]
  fn test_highest_source_id_wins_all_collisions() {
    crate::router_router_thread_initialize();
    test_apis::put_from_client_0(Some(message(255, 10)));
    test_apis::put_from_client_1(Some(message(255, 11)));
    test_apis::put_from_client_2(Some(message(255, 12)));
    test_apis::put_from_client_3(Some(message(255, 13)));
    crate::router_router_thread_timeTriggered();
    assert_eq!(test_apis::get_to_client_0(), Some(13));
    assert_eq!(test_apis::get_to_client_1(), Some(13));
    assert_eq!(test_apis::get_to_client_2(), Some(13));
    assert_eq!(test_apis::get_to_client_3(), Some(13));
  }
}

mod GUMBOX_tests {
  use serial_test::serial;
  use proptest::prelude::*;

  use crate::test::util::*;
  use crate::testInitializeCB_macro;
  use crate::testComputeCB_macro;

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
    api_from_client_0: generators::option_strategy_default(generators::StarRouter_Data_Model_Message_strategy_default()),
    api_from_client_1: generators::option_strategy_default(generators::StarRouter_Data_Model_Message_strategy_default()),
    api_from_client_2: generators::option_strategy_default(generators::StarRouter_Data_Model_Message_strategy_default()),
    api_from_client_3: generators::option_strategy_default(generators::StarRouter_Data_Model_Message_strategy_default())
  }
}
