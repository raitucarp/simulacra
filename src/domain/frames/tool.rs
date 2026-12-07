//! The 25 thinking tools a frame can use, each with the family it is listed under and the
//! shape its board takes. Keys are persisted in a frame's `kind_json`: never rename one.

use crate::domain::document::keyed::keyed_enum;

keyed_enum! {
    /// One thinking tool.
    ToolKey {
        SixHats => "six_hats",
        Ishikawa => "ishikawa",
        Eisenhower => "eisenhower",
        SecondOrder => "second_order",
        Iceberg => "iceberg",
        AbstractionLadder => "abstraction_ladder",
        DecisionMatrix => "decision_matrix",
        ImpactEffort => "impact_effort",
        ConnectionCircles => "connection_circles",
        LadderOfInference => "ladder_of_inference",
        ConflictResolution => "conflict_resolution",
        Sbi => "sbi",
        HardChoice => "hard_choice",
        ZwickyBox => "zwicky_box",
        OodaLoop => "ooda_loop",
        MintoPyramid => "minto_pyramid",
        ConceptMap => "concept_map",
        Cynefin => "cynefin",
        ProductiveThinking => "productive_thinking",
        Inversion => "inversion",
        IssueTree => "issue_tree",
        SpeedOrQuality => "speed_or_quality",
        /// Five whys is one of its modes.
        FirstPrinciples => "first_principles",
        BalancingLoop => "balancing_loop",
        ReinforcingLoop => "reinforcing_loop",
    }
}

keyed_enum! {
    /// Where a tool is listed: the gallery's tabs and the post menu's groups.
    Family {
        Decide => "decide",
        Solve => "solve",
        System => "system",
        Say => "say",
    }
}

keyed_enum! {
    /// The layout a board takes; each has one renderer.
    Shape {
        /// Two axes, four quadrants (and an optional centre).
        Grid2x2 => "grid2x2",
        /// Stacked levels or rungs.
        Levels => "levels",
        /// A root and its branches, drawn sideways.
        Tree => "tree",
        /// Steps in order, left to right.
        Steps => "steps",
        /// One lane per point of view.
        Perspectives => "perspectives",
        /// Rows and columns.
        Table => "table",
        /// Nodes joined by signed links, round a loop with its R or B badge.
        LoopMap => "loop_map",
        /// Elements round a circle, joined by curved signed arrows.
        Circle => "circle",
        /// Concepts anywhere on a plane, joined by labelled arrows.
        Map => "map",
    }
}

/// The tools whose board, places and prompts are built. Only these are offered in menus,
/// the gallery and the palette; the others are registered so their frames still load.
pub const READY: &[ToolKey] = &[
    ToolKey::Eisenhower,
    ToolKey::SixHats,
    ToolKey::DecisionMatrix,
    ToolKey::ZwickyBox,
    ToolKey::ImpactEffort,
    ToolKey::HardChoice,
    ToolKey::SpeedOrQuality,
    ToolKey::Cynefin,
    ToolKey::ProductiveThinking,
    ToolKey::Inversion,
    ToolKey::Sbi,
    ToolKey::OodaLoop,
    ToolKey::ConflictResolution,
    ToolKey::LadderOfInference,
    ToolKey::AbstractionLadder,
    ToolKey::Iceberg,
    ToolKey::MintoPyramid,
    ToolKey::SecondOrder,
    ToolKey::IssueTree,
    ToolKey::FirstPrinciples,
    ToolKey::Ishikawa,
    ToolKey::ConnectionCircles,
    ToolKey::BalancingLoop,
    ToolKey::ReinforcingLoop,
    ToolKey::ConceptMap,
];

impl ToolKey {
    /// The family the tool is listed under.
    pub const fn family(self) -> Family {
        use ToolKey as T;
        match self {
            T::Eisenhower | T::ImpactEffort | T::DecisionMatrix | T::HardChoice | T::SixHats | T::Cynefin | T::OodaLoop | T::SpeedOrQuality | T::SecondOrder | T::Inversion => Family::Decide,
            T::FirstPrinciples | T::Ishikawa | T::IssueTree | T::AbstractionLadder | T::ZwickyBox | T::ProductiveThinking | T::ConflictResolution => Family::Solve,
            T::Iceberg | T::ConnectionCircles | T::ConceptMap | T::BalancingLoop | T::ReinforcingLoop => Family::System,
            T::MintoPyramid | T::Sbi | T::LadderOfInference => Family::Say,
        }
    }

    /// The shape of the tool's board.
    pub const fn shape(self) -> Shape {
        use ToolKey as T;
        match self {
            T::Eisenhower | T::ImpactEffort | T::HardChoice | T::SpeedOrQuality | T::Cynefin => Shape::Grid2x2,
            T::Iceberg | T::AbstractionLadder | T::LadderOfInference | T::MintoPyramid | T::SecondOrder => Shape::Levels,
            T::Ishikawa | T::IssueTree | T::FirstPrinciples => Shape::Tree,
            T::OodaLoop | T::ProductiveThinking | T::Sbi | T::Inversion | T::ConflictResolution => Shape::Steps,
            T::SixHats => Shape::Perspectives,
            T::DecisionMatrix | T::ZwickyBox => Shape::Table,
            T::BalancingLoop | T::ReinforcingLoop => Shape::LoopMap,
            T::ConnectionCircles => Shape::Circle,
            T::ConceptMap => Shape::Map,
        }
    }

    /// Whether the tool is built and may be offered.
    pub fn is_ready(self) -> bool {
        READY.contains(&self)
    }

    /// The ready tools of `family`, in catalogue order.
    pub fn ready_in(family: Family) -> impl Iterator<Item = Self> {
        Self::ALL.iter().copied().filter(move |tool| tool.family() == family && tool.is_ready())
    }
}
