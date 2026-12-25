---------------------------- MODULE Promotion ----------------------------
EXTENDS Integers, FiniteSets

CONSTANT Kind

Stages == 0..4

VARIABLES stage, bumpedBy, expired, published

TypeOK ==
  /\ stage \in Stages
  /\ bumpedBy \in {"none", "canary", "main", "dev", "nightly", "pr"}
  /\ expired \in BOOLEAN
  /\ published \in BOOLEAN

Init ==
  /\ stage = 0
  /\ bumpedBy = "none"
  /\ expired = FALSE
  /\ published = FALSE

Advance ==
  (CASE Kind = "content" -> stage' = IF stage = 0 THEN 1 ELSE IF stage = 1 THEN 4 ELSE stage
       [] Kind = "feature" -> stage' = IF stage < 3 THEN stage + 1 ELSE IF stage = 3 THEN 4 ELSE stage
       [] Kind = "breaking" -> stage' = IF stage < 4 THEN stage + 1 ELSE stage)
  /\ UNCHANGED <<bumpedBy, expired, published>>

BumpCanary ==
  /\ bumpedBy = "none"
  /\ bumpedBy' = "canary"
  /\ UNCHANGED <<stage, expired, published>>

BumpMain ==
  /\ bumpedBy = "none"
  /\ bumpedBy' = "main"
  /\ UNCHANGED <<stage, expired, published>>

Expire ==
  /\ ~expired
  /\ ~published
  /\ expired' = TRUE
  /\ UNCHANGED <<stage, bumpedBy, published>>

Publish ==
  /\ stage = 4
  /\ ~expired
  /\ ~published
  /\ published' = TRUE
  /\ UNCHANGED <<stage, bumpedBy, expired>>

Next ==
  \/ Advance
  \/ BumpCanary
  \/ BumpMain
  \/ Expire
  \/ Publish

VersionOnlyOnCanaryMain == bumpedBy # "none" => bumpedBy \in {"canary", "main"}
NoPublishWhenExpired == published => ~expired
ContentNeverNightlyOrCanary ==
  Kind = "content" => stage \in {0, 1, 4}

Spec == Init /\ [][Next]_<<stage, bumpedBy, expired, published>>
=============================================================================
