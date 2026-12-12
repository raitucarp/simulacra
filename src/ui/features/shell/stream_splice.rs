//! The smallest splice that turns the stream's old rows into its new ones, so the list keeps
//! its scroll position and measured heights when posts arrive or more load.

use crate::domain::PostId;

/// Identity of one stream row: a post, or the trailing load-more row (`None`).
pub(super) type RowKey = Option<PostId>;

/// `(start, old_end, new_len)` of the smallest range replacing `old` by `new`.
pub(super) fn changed_range(old: &[RowKey], new: &[RowKey]) -> (usize, usize, usize) {
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let max_suffix = old.len().min(new.len()) - prefix;
    let suffix = old.iter().rev().zip(new.iter().rev()).take(max_suffix).take_while(|(a, b)| a == b).count();
    (prefix, old.len() - suffix, new.len() - prefix - suffix)
}

#[cfg(test)]
mod tests {
    use super::{changed_range, RowKey};
    use crate::domain::PostId;

    fn keys(ids: &[&str]) -> Vec<RowKey> {
        ids.iter().map(|id| (!id.is_empty()).then(|| PostId::new(*id))).collect()
    }

    #[test]
    fn head_insert_and_load_more_splice_only_the_new_rows() {
        assert_eq!(changed_range(&keys(&["a", "b", ""]), &keys(&["n", "a", "b", ""])), (0, 0, 1));
        assert_eq!(changed_range(&keys(&["a", "b", ""]), &keys(&["a", "b", "c", "d", ""])), (2, 2, 2));
        assert_eq!(changed_range(&keys(&["a", "b"]), &keys(&["a", "b"])), (2, 2, 0));
        assert_eq!(changed_range(&keys(&["a", "x", "b"]), &keys(&["a", "b"])), (1, 2, 0));
    }
}
