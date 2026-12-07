//! The pictures of Frames, all in `illustrations/frames/` on the card canvas: one card per
//! thinking tool ([`FrameArt`], keyed like the tool), and the pictures of places and states
//! ([`FramePartArt`]): the six hats, the Cynefin domains, the quadrants of the Eisenhower,
//! impact–effort, hard-choice and speed-or-quality grids, the steps of the step-flow tools,
//! the kinds of cell of the decision matrix and Zwicky box, the issue-tree branch, the fishbone
//! bones, the first-principles places and the five whys, the one place of each system map, and
//! the empty slot.

use super::keys::{IllustrationKind, ILLUSTRATION_EXT, ILLUSTRATION_ROOT};

art_keys! {
    /// The card of one thinking tool (keys match `ToolKey`).
    FrameArt in "frames" as TraitCard {
        SixHats => "six_hats", Ishikawa => "ishikawa", Eisenhower => "eisenhower", SecondOrder => "second_order",
        Iceberg => "iceberg", AbstractionLadder => "abstraction_ladder", DecisionMatrix => "decision_matrix",
        ImpactEffort => "impact_effort", ConnectionCircles => "connection_circles", LadderOfInference => "ladder_of_inference",
        ConflictResolution => "conflict_resolution", Sbi => "sbi", HardChoice => "hard_choice", ZwickyBox => "zwicky_box",
        OodaLoop => "ooda_loop", MintoPyramid => "minto_pyramid", ConceptMap => "concept_map", Cynefin => "cynefin",
        ProductiveThinking => "productive_thinking", Inversion => "inversion", IssueTree => "issue_tree",
        SpeedOrQuality => "speed_or_quality", FirstPrinciples => "first_principles", BalancingLoop => "balancing_loop",
        ReinforcingLoop => "reinforcing_loop",
    }
}

art_keys! {
    /// The picture of a place or state on a board (keys are `<tool>_<region>` for quadrants).
    FramePartArt in "frames" as TraitCard {
        HatWhite => "hat_white", HatRed => "hat_red", HatBlack => "hat_black", HatYellow => "hat_yellow",
        HatGreen => "hat_green", HatBlue => "hat_blue",
        CynefinClear => "cynefin_clear", CynefinComplicated => "cynefin_complicated", CynefinComplex => "cynefin_complex",
        CynefinChaotic => "cynefin_chaotic", CynefinConfusion => "cynefin_confusion",
        EisenhowerDo => "eisenhower_do", EisenhowerSchedule => "eisenhower_schedule", EisenhowerDelegate => "eisenhower_delegate",
        EisenhowerDrop => "eisenhower_drop",
        ImpactEffortQuickWins => "impact_effort_quick_wins", ImpactEffortBigBets => "impact_effort_big_bets",
        ImpactEffortFillIns => "impact_effort_fill_ins", ImpactEffortMoneyPits => "impact_effort_money_pits",
        HardChoiceNoBrainer => "hard_choice_no_brainer", HardChoiceApplesOranges => "hard_choice_apples_oranges",
        HardChoiceBig => "hard_choice_big", HardChoiceHard => "hard_choice_hard",
        DecisionMatrixOption => "decision_matrix_option", DecisionMatrixCriterion => "decision_matrix_criterion", DecisionMatrixScore => "decision_matrix_score",
        ZwickyBoxParameter => "zwicky_box_parameter", ZwickyBoxValue => "zwicky_box_value",
        IssueTreeBranch => "issue_tree_branch",
        IshikawaPeople => "ishikawa_people", IshikawaMethods => "ishikawa_methods", IshikawaMachines => "ishikawa_machines",
        IshikawaMaterials => "ishikawa_materials", IshikawaMeasurements => "ishikawa_measurements", IshikawaEnvironment => "ishikawa_environment",
        FirstPrinciplesAssumption => "first_principles_assumption", FirstPrinciplesRebuild => "first_principles_rebuild",
        FirstPrinciplesWhy => "first_principles_why",
        ConnectionCirclesElement => "connection_circles_element", BalancingLoopVariable => "balancing_loop_variable",
        ReinforcingLoopVariable => "reinforcing_loop_variable", ConceptMapConcept => "concept_map_concept",
        SpeedOrQualityShipIt => "speed_or_quality_ship_it", SpeedOrQualityGoodEnough => "speed_or_quality_good_enough",
        SpeedOrQualityIterate => "speed_or_quality_iterate", SpeedOrQualityGetItRight => "speed_or_quality_get_it_right",
        LadderOfInferenceActions => "ladder_of_inference_actions", LadderOfInferenceBeliefs => "ladder_of_inference_beliefs",
        LadderOfInferenceConclusions => "ladder_of_inference_conclusions", LadderOfInferenceAssumptions => "ladder_of_inference_assumptions",
        LadderOfInferenceMeanings => "ladder_of_inference_meanings", LadderOfInferenceSelected => "ladder_of_inference_selected",
        LadderOfInferenceData => "ladder_of_inference_data",
        AbstractionLadderPurpose => "abstraction_ladder_purpose", AbstractionLadderWhy => "abstraction_ladder_why",
        AbstractionLadderProblem => "abstraction_ladder_problem", AbstractionLadderHow => "abstraction_ladder_how",
        AbstractionLadderAct => "abstraction_ladder_act",
        IcebergEvents => "iceberg_events", IcebergPatterns => "iceberg_patterns", IcebergStructures => "iceberg_structures",
        IcebergModels => "iceberg_models",
        MintoPyramidAnswer => "minto_pyramid_answer", MintoPyramidArguments => "minto_pyramid_arguments", MintoPyramidEvidence => "minto_pyramid_evidence",
        SecondOrderFirst => "second_order_first", SecondOrderSecond => "second_order_second", SecondOrderThird => "second_order_third",
        ProductiveThinkingGoingOn => "productive_thinking_going_on", ProductiveThinkingSuccess => "productive_thinking_success",
        ProductiveThinkingQuestion => "productive_thinking_question", ProductiveThinkingAnswers => "productive_thinking_answers",
        ProductiveThinkingForge => "productive_thinking_forge", ProductiveThinkingResources => "productive_thinking_resources",
        InversionGoal => "inversion_goal", InversionFail => "inversion_fail", InversionAvoid => "inversion_avoid",
        SbiSituation => "sbi_situation", SbiBehaviour => "sbi_behaviour", SbiImpact => "sbi_impact",
        OodaLoopObserve => "ooda_loop_observe", OodaLoopOrient => "ooda_loop_orient", OodaLoopDecide => "ooda_loop_decide", OodaLoopAct => "ooda_loop_act",
        ConflictResolutionWantA => "conflict_resolution_want_a", ConflictResolutionWantB => "conflict_resolution_want_b",
        ConflictResolutionNeedA => "conflict_resolution_need_a", ConflictResolutionNeedB => "conflict_resolution_need_b",
        ConflictResolutionGoal => "conflict_resolution_goal", ConflictResolutionWayOut => "conflict_resolution_way_out",
        SlotEmpty => "slot_empty",
    }
}

impl FrameArt {
    /// The card of the tool with key `key`.
    pub fn of_tool(key: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|art| art.key() == key)
    }
}

impl FramePartArt {
    /// The picture with key `key` (`eisenhower_do`, `hat_red`), if there is one.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|art| art.key() == key)
    }
}
