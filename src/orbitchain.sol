//SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;
contract orbit chain{
    struct collision alert{
        string satellite A;
        string satellite B;
        uint distance
        string risk level;
    

    }
    collision alert[] public alerts;    
    string memory_satA,
    string memory_satB,
    uint _distance,
    string memory _risk )public{
        alerts push(collision alert({
            satellite A: _satA,
            satellite B: _satB,
            distance: _distance,
            risk level: _risk
        }));
    }
 function get alert count() public view returns (uint){
     return alerts.length;
 }
}