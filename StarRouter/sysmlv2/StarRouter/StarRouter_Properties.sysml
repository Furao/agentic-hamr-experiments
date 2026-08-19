package StarRouter_Properties {
    private import HAMR::*;

    // Microkit domains 0 and 1 are reserved. Each process receives a unique domain.
    attribute Domain_Client_0 : CASE_Scheduling::Domain = 2;
    attribute Domain_Client_1 : CASE_Scheduling::Domain = 3;
    attribute Domain_Client_2 : CASE_Scheduling::Domain = 4;
    attribute Domain_Client_3 : CASE_Scheduling::Domain = 5;
    attribute Domain_Router : CASE_Scheduling::Domain = 6;
}
