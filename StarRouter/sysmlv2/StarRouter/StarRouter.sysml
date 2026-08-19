//@ HAMR: --platform Microkit --output-dir ../../hamr

package StarRouter {
    private import HAMR::*;
    private import StarRouter_Data_Model::*;
    private import StarRouter_Software::*;

    // REQ-001, REQ-002, REQ-017: flat five-partition Microkit architecture.
    part def StarRouter_System :> System {
        part client_0 : Client_0_Process;
        part client_1 : Client_1_Process;
        part client_2 : Client_2_Process;
        part client_3 : Client_3_Process;
        part router : Router_Process;
        part processor : Platform::StarRouter_Processor;

        // Client-to-router message paths identify each source for REQ-014 priority.
        connection client_0_to_router : PortConnection connect
            client_0.tx to router.from_client_0;
        connection client_1_to_router : PortConnection connect
            client_1.tx to router.from_client_1;
        connection client_2_to_router : PortConnection connect
            client_2.tx to router.from_client_2;
        connection client_3_to_router : PortConnection connect
            client_3.tx to router.from_client_3;

        // Router-to-client value paths implement the four routing destinations.
        connection router_to_client_0 : PortConnection connect
            router.to_client_0 to client_0.rx;
        connection router_to_client_1 : PortConnection connect
            router.to_client_1 to client_1.rx;
        connection router_to_client_2 : PortConnection connect
            router.to_client_2 to client_2.rx;
        connection router_to_client_3 : PortConnection connect
            router.to_client_3 to client_3.rx;

        allocation client_0_binding : Deployment_Properties::Actual_Processor_Binding
            allocate client_0 to processor;
        allocation client_1_binding : Deployment_Properties::Actual_Processor_Binding
            allocate client_1 to processor;
        allocation client_2_binding : Deployment_Properties::Actual_Processor_Binding
            allocate client_2 to processor;
        allocation client_3_binding : Deployment_Properties::Actual_Processor_Binding
            allocate client_3 to processor;
        allocation router_binding : Deployment_Properties::Actual_Processor_Binding
            allocate router to processor;
    }

    // One thread per process is required by the Microkit backend.
    part def Client_0_Process :> Process {
        port tx : EventDataPort { out :>> type : Message; }
        port rx : EventDataPort {
            in :>> type : Base_Types::Unsigned_64;
            attribute :>> Queue_Size = 1;
        }
        attribute :>> Domain = StarRouter_Properties::Domain_Client_0;
        part client_0_thread : Client_0;
        connection tx_connection : PortConnection connect client_0_thread.tx to tx;
        connection rx_connection : PortConnection connect rx to client_0_thread.rx;
    }

    part def Client_1_Process :> Process {
        port tx : EventDataPort { out :>> type : Message; }
        port rx : EventDataPort {
            in :>> type : Base_Types::Unsigned_64;
            attribute :>> Queue_Size = 1;
        }
        attribute :>> Domain = StarRouter_Properties::Domain_Client_1;
        part client_1_thread : Client_1;
        connection tx_connection : PortConnection connect client_1_thread.tx to tx;
        connection rx_connection : PortConnection connect rx to client_1_thread.rx;
    }

    part def Client_2_Process :> Process {
        port tx : EventDataPort { out :>> type : Message; }
        port rx : EventDataPort {
            in :>> type : Base_Types::Unsigned_64;
            attribute :>> Queue_Size = 1;
        }
        attribute :>> Domain = StarRouter_Properties::Domain_Client_2;
        part client_2_thread : Client_2;
        connection tx_connection : PortConnection connect client_2_thread.tx to tx;
        connection rx_connection : PortConnection connect rx to client_2_thread.rx;
    }

    part def Client_3_Process :> Process {
        port tx : EventDataPort { out :>> type : Message; }
        port rx : EventDataPort {
            in :>> type : Base_Types::Unsigned_64;
            attribute :>> Queue_Size = 1;
        }
        attribute :>> Domain = StarRouter_Properties::Domain_Client_3;
        part client_3_thread : Client_3;
        connection tx_connection : PortConnection connect client_3_thread.tx to tx;
        connection rx_connection : PortConnection connect rx to client_3_thread.rx;
    }

    part def Router_Process :> Process {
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

        attribute :>> Domain = StarRouter_Properties::Domain_Router;
        part router_thread : Router;

        connection in_0 : PortConnection connect from_client_0 to router_thread.from_client_0;
        connection in_1 : PortConnection connect from_client_1 to router_thread.from_client_1;
        connection in_2 : PortConnection connect from_client_2 to router_thread.from_client_2;
        connection in_3 : PortConnection connect from_client_3 to router_thread.from_client_3;
        connection out_0 : PortConnection connect router_thread.to_client_0 to to_client_0;
        connection out_1 : PortConnection connect router_thread.to_client_1 to to_client_1;
        connection out_2 : PortConnection connect router_thread.to_client_2 to to_client_2;
        connection out_3 : PortConnection connect router_thread.to_client_3 to to_client_3;
    }
}
