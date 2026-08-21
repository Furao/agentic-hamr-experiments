//@ HAMR: --platform Microkit --output-dir ../../hamr

package Platform {
    private import HAMR::*;
    private import open_platform::*;

    part def Proc :> Processor {
        attribute :>> Frame_Period = 1950 [ms];
        attribute :>> Clock_Period = 2 [ms];
        attribute :>> Max_Domain = 6;
    }

    part def ZCU102_Impl :> System {
        part proc : Proc;
        part seL4 : open_platform::seL4;

        allocation allo :  Deployment_Properties::Actual_Processor_Binding
            allocate seL4 to proc; // (reference (proc)) applies to seL4

        language "GUMBO" /*{
            composition mavlink_firewall {
                components
                    ardupilot = seL4.ArduPilot.ArduPilot;
                    tx = seL4.TxFirewall.TxFirewall;
                    driver = seL4.LowLevelEthernetDriver.LowLevelEthernetDriver;
                    rx = seL4.RxFirewall.RxFirewall;
                    mav = seL4.MavlinkFirewall.MavlinkFirewall;

                ports
                    mav_in0 = mav.MavlinkFramesIn0;
                    mav_in1 = mav.MavlinkFramesIn1;
                    mav_in2 = mav.MavlinkFramesIn2;
                    mav_in3 = mav.MavlinkFramesIn3;
                    mav_out0 = mav.EthernetFramesRxOut0;
                    mav_out1 = mav.EthernetFramesRxOut1;
                    mav_out2 = mav.EthernetFramesRxOut2;
                    mav_out3 = mav.EthernetFramesRxOut3;

                schema {
                    ardupilot;
                    tx;
                    driver;
                    rx;
                    mav
                }

                property HLR_19_Block_Flash_Bootloader
                  "RC_INSPECTA_00-HLR-19 / REQ-013 / REQ-014: flash and bootloader
                  |commands are absent from every
                  |MavlinkFirewall output lane" {
                    after mav "lane 0 prohibited command is dropped":
                        HasEvent(mav_in0) and
                        GumboLib::GUMBO__Library::mavlink_is_flash_bootloader_command(mav_in0)
                        implies not HasEvent(mav_out0);
                    after mav "lane 1 prohibited command is dropped":
                        HasEvent(mav_in1) and
                        GumboLib::GUMBO__Library::mavlink_is_flash_bootloader_command(mav_in1)
                        implies not HasEvent(mav_out1);
                    after mav "lane 2 prohibited command is dropped":
                        HasEvent(mav_in2) and
                        GumboLib::GUMBO__Library::mavlink_is_flash_bootloader_command(mav_in2)
                        implies not HasEvent(mav_out2);
                    after mav "lane 3 prohibited command is dropped":
                        HasEvent(mav_in3) and
                        GumboLib::GUMBO__Library::mavlink_is_flash_bootloader_command(mav_in3)
                        implies not HasEvent(mav_out3);
                }
            }
        }*/
    }

    part def ZCU102_Impl_MOCK :> ZCU102_Impl {
        part :>> seL4 : open_platform::seL4_MOCK;
    }

}
