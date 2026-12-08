//! What agents are told about the tree tools: one ask per fixed place and one for a child.
//! The asks carry each tool's logic: issue-tree branches split with no gaps and no overlaps
//! (MECE), fishbone causes sit in the six classic categories, and five whys asks one why at
//! a time, each of the answer before it.

use crate::domain::frames::{ToolKey, ToolPrompt};

const DEEPER: &str = "the answer to \"why does that happen?\" asked of the step before it, one cause deeper";

pub const ISSUE_TREE: ToolPrompt = ToolPrompt {
    name: "issue tree",
    brief: "It breaks a question into smaller questions, level by level, so that the parts under each one cover all of it with no gaps and no overlaps (mutually exclusive, collectively exhaustive).",
    asks: &[
        ("branch", "one part of the question, a smaller question that does not overlap the parts already there, so the parts together can cover the whole question"),
        ("sub_branch", "one smaller part of the branch it goes under, that does not overlap that branch's other parts, so together they can cover it"),
    ],
};

pub const ISHIKAWA: ToolPrompt = ToolPrompt {
    name: "fishbone (Ishikawa) diagram",
    brief: "It sorts the possible causes of a problem, the head, into the six classic categories, the bones (people, methods, machines, materials, measurements, environment), so no kind of cause is missed.",
    asks: &[
        ("people", "one possible cause of the problem that comes from people: their skills, training, workload or how they communicate"),
        ("methods", "one possible cause of the problem that comes from methods: the process, the rules or the way the work is done"),
        ("machines", "one possible cause of the problem that comes from machines: the tools, equipment or software used"),
        ("materials", "one possible cause of the problem that comes from materials: the inputs, parts, data or information used"),
        ("measurements", "one possible cause of the problem that comes from measurements: how the work is measured, inspected or checked"),
        ("environment", "one possible cause of the problem that comes from the environment: the place, the conditions, the timing or the wider context"),
        ("sub_cause", "one deeper cause behind the cause it goes under: why that cause happens"),
    ],
};

pub const FIRST_PRINCIPLES: ToolPrompt = ToolPrompt {
    name: "first principles",
    brief: "It breaks a problem down past what is usually assumed to the parts known to be true, then builds new answers up from those; its five whys mode asks why, one answer at a time, until the root cause shows.",
    asks: &[
        ("assumption", "one thing commonly assumed about this problem that may not be true"),
        ("truth", "one fundamental fact, surely true, that tests the assumption it goes under"),
        ("rebuild", "one new answer to the question built only from fundamental truths, not from the usual assumptions"),
        ("why_1", "the first answer to \"why does this happen?\" asked of the problem itself"),
        ("why_2", DEEPER),
        ("why_3", DEEPER),
        ("why_4", DEEPER),
        ("why_5", "the answer to \"why does that happen?\" asked of the step before it: the root cause to fix"),
    ],
};

/// The prompts of a tree tool (`None` for any other).
pub fn tree_prompt(tool: ToolKey) -> Option<&'static ToolPrompt> {
    match tool {
        ToolKey::IssueTree => Some(&ISSUE_TREE),
        ToolKey::Ishikawa => Some(&ISHIKAWA),
        ToolKey::FirstPrinciples => Some(&FIRST_PRINCIPLES),
        _ => None,
    }
}
