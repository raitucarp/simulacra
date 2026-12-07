//! Palette commands of Frames: "Think it through…" opens the gallery, and each ready tool has
//! its own command opening the gallery on that tool's question step.
//!
//! To add a tool's command: a `CommandId` variant (`ids.rs`, on the frames line), its row in
//! the registry (`specs.rs`), its category arm, its locale keys (`palette.cmd.frame_<tool>`
//! and `_keywords`), the variant in the shell dispatcher's frames arm, and a pair below.

use crate::domain::frames::ToolKey;
use crate::ui::features::command_palette::CommandId;

/// Each tool command and its tool.
pub const TOOL_COMMANDS: &[(CommandId, ToolKey)] = &[
    (CommandId::FrameEisenhower, ToolKey::Eisenhower),
    (CommandId::FrameSixHats, ToolKey::SixHats),
    (CommandId::FrameDecisionMatrix, ToolKey::DecisionMatrix),
    (CommandId::FrameZwickyBox, ToolKey::ZwickyBox),
    (CommandId::FrameConnectionCircles, ToolKey::ConnectionCircles),
    (CommandId::FrameBalancingLoop, ToolKey::BalancingLoop),
    (CommandId::FrameReinforcingLoop, ToolKey::ReinforcingLoop),
    (CommandId::FrameConceptMap, ToolKey::ConceptMap),
    (CommandId::FrameImpactEffort, ToolKey::ImpactEffort),
    (CommandId::FrameHardChoice, ToolKey::HardChoice),
    (CommandId::FrameSpeedOrQuality, ToolKey::SpeedOrQuality),
    (CommandId::FrameCynefin, ToolKey::Cynefin),
    (CommandId::FrameLadderOfInference, ToolKey::LadderOfInference),
    (CommandId::FrameAbstractionLadder, ToolKey::AbstractionLadder),
    (CommandId::FrameIceberg, ToolKey::Iceberg),
    (CommandId::FrameMintoPyramid, ToolKey::MintoPyramid),
    (CommandId::FrameSecondOrder, ToolKey::SecondOrder),
    (CommandId::FrameProductiveThinking, ToolKey::ProductiveThinking),
    (CommandId::FrameInversion, ToolKey::Inversion),
    (CommandId::FrameSbi, ToolKey::Sbi),
    (CommandId::FrameOodaLoop, ToolKey::OodaLoop),
    (CommandId::FrameConflictResolution, ToolKey::ConflictResolution),
    (CommandId::FrameIssueTree, ToolKey::IssueTree),
    (CommandId::FrameFirstPrinciples, ToolKey::FirstPrinciples),
    (CommandId::FrameIshikawa, ToolKey::Ishikawa),
];

/// The tool `id` starts, if it is a tool command.
pub fn tool_of(id: CommandId) -> Option<ToolKey> {
    TOOL_COMMANDS.iter().find(|(command, _)| *command == id).map(|(_, tool)| *tool)
}
