package StarRouter_Software {
    private import HAMR::*;
    private import StarRouter_Data_Model::*;

    // REQ-007, REQ-008, REQ-009: common client interface and timing.
    part def Client_Thread :> Thread {
        port tx : EventDataPort {
            out :>> type : Message;
        }
        port rx : EventDataPort {
            in :>> type : Base_Types::Unsigned_64;
            attribute :>> Queue_Size = 1;
        }

        attribute :>> Period = 2 [s];
        attribute :>> Dispatch_Protocol = Supported_Dispatch_Protocols::Periodic;
        attribute :>> Implementation_Language = Implementation_Languages::Rust;

        // DECISION: reusable-component contract style per hamr-sysml-patterns.md §2.
        // PRNG state is implementation-local per §4; the contract constrains results.
        // Logging is represented by a requirement-significant latch per §7. A later
        // implementation test must separately observe the logging side effect.
        language "GUMBO" /*{
            state
                last_received: Base_Types::Unsigned_64;

            functions
                def validDestination(d: Base_Types::Unsigned_8): Base_Types::Boolean :=
                    (d <= 8 [u8]) or (d == 255 [u8]);

            integration
                guarantee CLIENT_REQ_002_Destination_Set:
                    validDestination(tx.destination);

            initialize
                modifies (last_received);
                guarantee CLIENT_REQ_003_Init_Last_Received:
                    last_received == 0 [u64];

            compute
                modifies (last_received);

                guarantee CLIENT_REQ_002_Send_One_Message:
                    MustSend(tx);

                guarantee CLIENT_REQ_002_Destination_Set:
                    validDestination(tx.destination);

                guarantee CLIENT_REQ_003_Latch_Received_Value:
                    HasEvent(rx) implies (last_received == rx);

                guarantee CLIENT_REQ_004_No_Input_Preserves_Latch:
                    (not HasEvent(rx)) implies (last_received == In(last_received));
        }*/
    }

    // Separate definitions preserve the four requirement-level client identities in
    // generated component names while sharing the same structural interface.
    part def Client_0 :> Client_Thread {}
    part def Client_1 :> Client_Thread {}
    part def Client_2 :> Client_Thread {}
    part def Client_3 :> Client_Thread {}

    // REQ-010 through REQ-014: four source-identified inputs and four destination outputs.
    part def Router :> Thread {
        port from_client_0 : EventDataPort {
            in :>> type : Message;
            attribute :>> Queue_Size = 1;
        }
        port from_client_1 : EventDataPort {
            in :>> type : Message;
            attribute :>> Queue_Size = 1;
        }
        port from_client_2 : EventDataPort {
            in :>> type : Message;
            attribute :>> Queue_Size = 1;
        }
        port from_client_3 : EventDataPort {
            in :>> type : Message;
            attribute :>> Queue_Size = 1;
        }

        port to_client_0 : EventDataPort { out :>> type : Base_Types::Unsigned_64; }
        port to_client_1 : EventDataPort { out :>> type : Base_Types::Unsigned_64; }
        port to_client_2 : EventDataPort { out :>> type : Base_Types::Unsigned_64; }
        port to_client_3 : EventDataPort { out :>> type : Base_Types::Unsigned_64; }

        attribute :>> Period = 1 [s];
        attribute :>> Dispatch_Protocol = Supported_Dispatch_Protocols::Periodic;
        attribute :>> Implementation_Language = Implementation_Languages::Rust;

        // DECISION: reusable-component contract style per hamr-sysml-patterns.md §2.
        // Each output is specified independently. Candidate tests are ordered from
        // source 3 down to source 0, implementing REQ-014 without context assumptions.
        language "GUMBO" /*{
            functions
                def routesTo(m: StarRouter_Data_Model::Message,
                             d: Base_Types::Unsigned_8): Base_Types::Boolean :=
                    (m.destination == d) or (m.destination == 255 [u8]);

                // Keep field selection inside a typed helper.  This avoids a HAMR
                // Rust-backend name-resolution defect for direct port.payload uses
                // in MustSend while preserving the exact payload-forwarding contract.
                def payloadOf(m: StarRouter_Data_Model::Message): Base_Types::Unsigned_64 :=
                    m.payload;

            compute
                // Destination client 0: highest matching source wins.
                guarantee ROUTER_REQ_006_To_0_From_3:
                    (HasEvent(from_client_3) and routesTo(from_client_3, 0 [u8]))
                    implies MustSend(to_client_0, payloadOf(from_client_3));
                guarantee ROUTER_REQ_006_To_0_From_2:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 0 [u8]))
                    and HasEvent(from_client_2) and routesTo(from_client_2, 0 [u8])
                    implies MustSend(to_client_0, payloadOf(from_client_2));
                guarantee ROUTER_REQ_006_To_0_From_1:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 0 [u8]))
                    and (not HasEvent(from_client_2) or not routesTo(from_client_2, 0 [u8]))
                    and HasEvent(from_client_1) and routesTo(from_client_1, 0 [u8])
                    implies MustSend(to_client_0, payloadOf(from_client_1));
                guarantee ROUTER_REQ_006_To_0_From_0:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 0 [u8]))
                    and (not HasEvent(from_client_2) or not routesTo(from_client_2, 0 [u8]))
                    and (not HasEvent(from_client_1) or not routesTo(from_client_1, 0 [u8]))
                    and HasEvent(from_client_0) and routesTo(from_client_0, 0 [u8])
                    implies MustSend(to_client_0, payloadOf(from_client_0));
                guarantee ROUTER_REQ_008_No_Candidate_To_0:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 0 [u8]))
                    and (not HasEvent(from_client_2) or not routesTo(from_client_2, 0 [u8]))
                    and (not HasEvent(from_client_1) or not routesTo(from_client_1, 0 [u8]))
                    and (not HasEvent(from_client_0) or not routesTo(from_client_0, 0 [u8]))
                    implies NoSend(to_client_0);

                // Destination client 1: highest matching source wins.
                guarantee ROUTER_REQ_006_To_1_From_3:
                    (HasEvent(from_client_3) and routesTo(from_client_3, 1 [u8]))
                    implies MustSend(to_client_1, payloadOf(from_client_3));
                guarantee ROUTER_REQ_006_To_1_From_2:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 1 [u8]))
                    and HasEvent(from_client_2) and routesTo(from_client_2, 1 [u8])
                    implies MustSend(to_client_1, payloadOf(from_client_2));
                guarantee ROUTER_REQ_006_To_1_From_1:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 1 [u8]))
                    and (not HasEvent(from_client_2) or not routesTo(from_client_2, 1 [u8]))
                    and HasEvent(from_client_1) and routesTo(from_client_1, 1 [u8])
                    implies MustSend(to_client_1, payloadOf(from_client_1));
                guarantee ROUTER_REQ_006_To_1_From_0:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 1 [u8]))
                    and (not HasEvent(from_client_2) or not routesTo(from_client_2, 1 [u8]))
                    and (not HasEvent(from_client_1) or not routesTo(from_client_1, 1 [u8]))
                    and HasEvent(from_client_0) and routesTo(from_client_0, 1 [u8])
                    implies MustSend(to_client_1, payloadOf(from_client_0));
                guarantee ROUTER_REQ_008_No_Candidate_To_1:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 1 [u8]))
                    and (not HasEvent(from_client_2) or not routesTo(from_client_2, 1 [u8]))
                    and (not HasEvent(from_client_1) or not routesTo(from_client_1, 1 [u8]))
                    and (not HasEvent(from_client_0) or not routesTo(from_client_0, 1 [u8]))
                    implies NoSend(to_client_1);

                // Destination client 2: highest matching source wins.
                guarantee ROUTER_REQ_006_To_2_From_3:
                    (HasEvent(from_client_3) and routesTo(from_client_3, 2 [u8]))
                    implies MustSend(to_client_2, payloadOf(from_client_3));
                guarantee ROUTER_REQ_006_To_2_From_2:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 2 [u8]))
                    and HasEvent(from_client_2) and routesTo(from_client_2, 2 [u8])
                    implies MustSend(to_client_2, payloadOf(from_client_2));
                guarantee ROUTER_REQ_006_To_2_From_1:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 2 [u8]))
                    and (not HasEvent(from_client_2) or not routesTo(from_client_2, 2 [u8]))
                    and HasEvent(from_client_1) and routesTo(from_client_1, 2 [u8])
                    implies MustSend(to_client_2, payloadOf(from_client_1));
                guarantee ROUTER_REQ_006_To_2_From_0:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 2 [u8]))
                    and (not HasEvent(from_client_2) or not routesTo(from_client_2, 2 [u8]))
                    and (not HasEvent(from_client_1) or not routesTo(from_client_1, 2 [u8]))
                    and HasEvent(from_client_0) and routesTo(from_client_0, 2 [u8])
                    implies MustSend(to_client_2, payloadOf(from_client_0));
                guarantee ROUTER_REQ_008_No_Candidate_To_2:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 2 [u8]))
                    and (not HasEvent(from_client_2) or not routesTo(from_client_2, 2 [u8]))
                    and (not HasEvent(from_client_1) or not routesTo(from_client_1, 2 [u8]))
                    and (not HasEvent(from_client_0) or not routesTo(from_client_0, 2 [u8]))
                    implies NoSend(to_client_2);

                // Destination client 3: highest matching source wins.
                guarantee ROUTER_REQ_006_To_3_From_3:
                    (HasEvent(from_client_3) and routesTo(from_client_3, 3 [u8]))
                    implies MustSend(to_client_3, payloadOf(from_client_3));
                guarantee ROUTER_REQ_006_To_3_From_2:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 3 [u8]))
                    and HasEvent(from_client_2) and routesTo(from_client_2, 3 [u8])
                    implies MustSend(to_client_3, payloadOf(from_client_2));
                guarantee ROUTER_REQ_006_To_3_From_1:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 3 [u8]))
                    and (not HasEvent(from_client_2) or not routesTo(from_client_2, 3 [u8]))
                    and HasEvent(from_client_1) and routesTo(from_client_1, 3 [u8])
                    implies MustSend(to_client_3, payloadOf(from_client_1));
                guarantee ROUTER_REQ_006_To_3_From_0:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 3 [u8]))
                    and (not HasEvent(from_client_2) or not routesTo(from_client_2, 3 [u8]))
                    and (not HasEvent(from_client_1) or not routesTo(from_client_1, 3 [u8]))
                    and HasEvent(from_client_0) and routesTo(from_client_0, 3 [u8])
                    implies MustSend(to_client_3, payloadOf(from_client_0));
                guarantee ROUTER_REQ_008_No_Candidate_To_3:
                    (not HasEvent(from_client_3) or not routesTo(from_client_3, 3 [u8]))
                    and (not HasEvent(from_client_2) or not routesTo(from_client_2, 3 [u8]))
                    and (not HasEvent(from_client_1) or not routesTo(from_client_1, 3 [u8]))
                    and (not HasEvent(from_client_0) or not routesTo(from_client_0, 3 [u8]))
                    implies NoSend(to_client_3);
        }*/
    }
}
