//! What a request costs (Google's Gemini API pricing for image models): a fixed price per
//! output image by size, plus input tokens (about 1,120 per input image, plus the prompt's).

use serde_json::Value;

/// US dollars per input token ($1.50 per million).
pub const INPUT_USD_PER_TOKEN: f64 = 1.50 / 1_000_000.0;
/// US dollars per output token that is not image (text and thinking: $7.50 per million).
pub const TEXT_OUT_USD_PER_TOKEN: f64 = 7.50 / 1_000_000.0;
/// Thinking tokens a 2K sheet reply used in the pilot (about 1,160), for the estimate.
pub const ESTIMATED_THINKING_TOKENS: u64 = 1_200;
/// Input tokens one image is billed as, roughly.
pub const TOKENS_PER_INPUT_IMAGE: u64 = 1_120;
/// Images sent with each request (the anchor and the reference).
pub const INPUT_IMAGES: u64 = 2;

/// The share of the price a batch request costs (Batch mode is half price).
pub const BATCH_SHARE: f64 = 0.5;

/// US dollars per output image of `size` (`1K`, `2K` or `4K`).
pub fn image_price(size: &str) -> Option<f64> {
    match size {
        "1K" => Some(0.0336),
        "2K" => Some(0.0504),
        "4K" => Some(0.113),
        _ => None,
    }
}

/// Rough input tokens of a prompt (about four characters a token).
pub fn prompt_tokens(prompt: &str) -> u64 {
    (prompt.chars().count() as u64).div_ceil(4)
}

/// Estimated input tokens of a request with `prompt`.
pub fn estimated_input_tokens(prompt: &str) -> u64 {
    INPUT_IMAGES * TOKENS_PER_INPUT_IMAGE + prompt_tokens(prompt)
}

/// Estimated US dollars of one request with `prompt` returning one image of `size`.
pub fn estimate(prompt: &str, size: &str) -> f64 {
    image_price(size).unwrap_or(0.0)
        + estimated_input_tokens(prompt) as f64 * INPUT_USD_PER_TOKEN
        + ESTIMATED_THINKING_TOKENS as f64 * TEXT_OUT_USD_PER_TOKEN
}

/// Output tokens that are not image: `candidatesTokenCount` minus the IMAGE entries of
/// `candidatesTokensDetails` (thinking and any text).
fn text_out_tokens(usage: &Value) -> u64 {
    let all = usage.get("candidatesTokenCount").and_then(Value::as_u64).unwrap_or(0);
    let image: u64 = usage.get("candidatesTokensDetails").and_then(Value::as_array).map_or(0, |details| {
        details.iter().filter(|d| d.get("modality").and_then(Value::as_str) == Some("IMAGE")).filter_map(|d| d.get("tokenCount").and_then(Value::as_u64)).sum()
    });
    all.saturating_sub(image) + usage.get("thoughtsTokenCount").and_then(Value::as_u64).unwrap_or(0)
}

/// US dollars a reply cost: its billed input tokens (`usageMetadata.promptTokenCount`, else the
/// estimate), its text and thinking output, plus the image, when one came back.
pub fn actual(usage: &Value, prompt: &str, size: &str, got_image: bool) -> f64 {
    let input = usage.get("promptTokenCount").and_then(Value::as_u64).unwrap_or_else(|| estimated_input_tokens(prompt));
    let image = if got_image { image_price(size).unwrap_or(0.0) } else { 0.0 };
    input as f64 * INPUT_USD_PER_TOKEN + text_out_tokens(usage) as f64 * TEXT_OUT_USD_PER_TOKEN + image
}

/// Dollars with four decimals (`$0.0504`).
pub fn usd(amount: f64) -> String {
    format!("${amount:.4}")
}
