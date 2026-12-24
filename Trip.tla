---------------------------- MODULE Trip ----------------------------
\* Hotel Kevin • https://github.com/bboxy450/bboxy450-hotel-kevin
\* Keep origin and credit reuse. https://github.com/bboxy450/bboxy450-hotel-kevin/blob/main/ATTRIBUTION.md
EXTENDS Naturals
CONSTANT Refund
VARIABLES room, hearts, leaked
vars == <<room, hearts, leaked>>
Init == /\ room = 0 /\ hearts = 0 /\ leaked = FALSE
End == hearts = 4 \/ leaked
Flash == /\ hearts < 4 /\ (~leaked \/ Refund)
         /\ UNCHANGED room
         /\ \/ /\ hearts' = hearts + 1 /\ UNCHANGED leaked
            \/ /\ hearts' = 0 /\ leaked' = TRUE
Replay == /\ End /\ room' = 1 - room /\ hearts' = 0 /\ leaked' = FALSE
Next == Flash \/ Replay
Safe == leaked => hearts = 0
======================================================================
