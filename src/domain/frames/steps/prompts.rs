//! What agents are told for each step-flow tool: the brief, an ask per step, and each step's
//! English name (used when a step is built on the ones before it).

use super::super::prompts::ToolPrompt;
use super::super::tool::ToolKey;

const PRODUCTIVE_THINKING: ToolPrompt = ToolPrompt {
    name: "productive thinking model",
    brief: "It works through a problem in six steps, from understanding what is going on to a plan with people and means, each step building on the one before.",
    asks: &[
        ("going_on", "one thing that is going on: a fact about the problem, what it affects, or what is wanted"),
        ("success", "one sign of success: what will be true once the problem is solved"),
        ("question", "the problem restated as one question that starts with \"How might we\""),
        ("answers", "one possible answer to that question, however unusual"),
        ("forge", "the most promising answer made stronger: what it keeps, what it fixes and how it meets the sign of success"),
        ("resources", "one next action that puts the solution to work, with who does it"),
    ],
};

const INVERSION: ToolPrompt = ToolPrompt {
    name: "inversion method",
    brief: "It reaches a goal by first asking what would surely make it fail, then avoiding exactly that.",
    asks: &[
        ("goal", "the goal in one sentence: what success looks like"),
        ("fail", "one thing that would surely make the goal fail"),
        ("avoid", "one thing to avoid, or to do instead, so that this failure does not happen"),
    ],
};

const SBI: ToolPrompt = ToolPrompt {
    name: "situation-behaviour-impact feedback model",
    brief: "It gives feedback by naming the situation, the behaviour seen and its impact, without judging the person.",
    asks: &[
        ("situation", "the situation: when and where it happened, specific and brief"),
        ("behaviour", "the behaviour: what the person did or said, as an observable fact with no judgement"),
        ("impact", "the impact: how that behaviour affected you, the team or the work, said in the first person"),
    ],
};

const OODA_LOOP: ToolPrompt = ToolPrompt {
    name: "OODA loop",
    brief: "It decides under uncertainty by going round observe, orient, decide and act, then observing again.",
    asks: &[
        ("observe", "one fact observed about the situation as it is now"),
        ("orient", "what the observations mean: one way to read the situation, given what is known"),
        ("decide", "one decision about what to do, chosen from what that reading suggests"),
        ("act", "one concrete action that carries the decision out, small enough to start now"),
    ],
};

const CONFLICT_RESOLUTION: ToolPrompt = ToolPrompt {
    name: "conflict resolution diagram",
    brief: "It settles a conflict by tracing two opposing wants back to the needs behind them and the goal both sides share, then finding the assumption that keeps them apart.",
    asks: &[
        ("want_a", "what one side wants: the position it takes in the conflict"),
        ("want_b", "what the other side wants, which cannot be had together with the first side's want"),
        ("need_a", "the need behind the first side's want: why it wants that"),
        ("need_b", "the need behind the other side's want: why it wants that"),
        ("goal", "the goal both sides share, which both needs serve"),
        ("way_out", "one way to meet both needs without either want: an assumption behind the conflict that need not hold, and what to do instead"),
    ],
};

/// The prompts of a step-flow `tool`.
pub(in crate::domain::frames) fn tool_prompt(tool: ToolKey) -> Option<&'static ToolPrompt> {
    match tool {
        ToolKey::ProductiveThinking => Some(&PRODUCTIVE_THINKING),
        ToolKey::Inversion => Some(&INVERSION),
        ToolKey::Sbi => Some(&SBI),
        ToolKey::OodaLoop => Some(&OODA_LOOP),
        ToolKey::ConflictResolution => Some(&CONFLICT_RESOLUTION),
        _ => None,
    }
}

/// The English name of the step with region `key`, for prompts.
pub fn step_name(key: &str) -> &'static str {
    match key {
        "going_on" => "What is going on",
        "success" => "What success is",
        "question" => "The question",
        "answers" => "Answers",
        "forge" => "The solution",
        "resources" => "Next actions",
        "goal" => "The goal",
        "fail" => "How it could fail",
        "avoid" => "What to avoid",
        "situation" => "Situation",
        "behaviour" => "Behaviour",
        "impact" => "Impact",
        "observe" => "Observe",
        "orient" => "Orient",
        "decide" => "Decide",
        "act" => "Act",
        "want_a" => "What one side wants",
        "want_b" => "What the other side wants",
        "need_a" => "The first side's need",
        "need_b" => "The other side's need",
        "way_out" => "A way out",
        _ => "A step",
    }
}
