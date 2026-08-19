package StarRouter_Data_Model {
    private import HAMR::*;

    // REQ-008: client-generated routing message.
    part def Message :> Data {
        part destination : Base_Types::Unsigned_8;
        part payload : Base_Types::Unsigned_64;
    }
}
