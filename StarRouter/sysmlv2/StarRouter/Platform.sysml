package Platform {
    private import HAMR::*;

    // REQ-007 and REQ-010: 2 s clients and 1 s router fit a 2 s major frame.
    part def StarRouter_Processor :> Processor {
        attribute :>> Frame_Period = 2 [s];
        attribute :>> Clock_Period = 1 [s];
    }
}
