//! The forge's paid calls (P12): "Describe them in words", "Hear them speak", "Test call" and
//! "Test image" each ask the host first, through [`ForgeEvent::Pay`]: the host runs the spend
//! confirm and charges today's budget, then says whether the call may go out.

use super::{DescribeStatus, ForgeEvent, ForgeView, HearStatus, Probe};
use crate::domain::embedding::estimate_tokens;
use crate::domain::post_actions::ActionPrompt;
use crate::domain::spend::SpendEstimate;
use gpui_kit::*;

/// Which paid call it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaidCall {
    Describe,
    Hear,
    TestCall,
    TestImage,
}

/// One paid call, as the host's spend check sees it.
#[derive(Debug, Clone)]
pub struct PaidAsk {
    pub call: PaidCall,
    pub prompt: ActionPrompt,
    /// The most tokens the reply may take.
    pub answer_tokens: u32,
    /// What the confirm states: one request, about its tokens, and the model it goes to.
    pub estimate: SpendEstimate,
}

impl ForgeView {
    /// Asks the host to allow `call` of `prompt`, sent to `model` with replies of up to
    /// `answer_tokens`; the host answers with [`Self::paid_allowed`] or [`Self::paid_refused`].
    pub(super) fn ask_to_pay(&mut self, call: PaidCall, prompt: ActionPrompt, (model, answer_tokens): (String, u32), cx: &mut Context<Self>) {
        let tokens = estimate_tokens([prompt.system.as_str(), prompt.user.as_str()]).saturating_add(answer_tokens);
        let estimate = SpendEstimate::one().with_tokens(tokens).with_model(model);
        cx.emit(ForgeEvent::Pay(PaidAsk { call, prompt, answer_tokens, estimate }));
    }

    /// The host allowed and charged `call`: it is sent.
    pub fn paid_allowed(&mut self, call: PaidCall, window: &mut Window, cx: &mut Context<Self>) {
        match call {
            PaidCall::Describe => self.send_describe(window, cx),
            PaidCall::Hear => self.send_hear(window, cx),
            PaidCall::TestCall => self.send_test_call(window, cx),
            PaidCall::TestImage => self.send_test_image(window, cx),
        }
    }

    /// `call` was not sent: the confirm closed without sending (`reason` is `None`), or the
    /// host refused it for `reason` (today's budget is used up).
    pub fn paid_refused(&mut self, call: PaidCall, reason: Option<String>, cx: &mut Context<Self>) {
        self.guide.thinking = false;
        match call {
            PaidCall::Describe => self.start.describe_status = reason.map_or(DescribeStatus::Idle, DescribeStatus::Failed),
            PaidCall::Hear => self.hear = reason.map_or(HearStatus::Idle, HearStatus::Failed),
            PaidCall::TestCall => self.engine.call = reason.map_or(Probe::Idle, Probe::Failed),
            PaidCall::TestImage => self.engine.image = reason.map_or(Probe::Idle, Probe::Failed),
        }
        cx.notify();
    }
}
