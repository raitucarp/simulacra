//! A small command-line parser: positional arguments, `--switch`es and `--flag value` (or
//! `--flag=value`) options, which may repeat.

use std::path::PathBuf;

/// Parsed arguments.
#[derive(Debug, Default, Clone)]
pub struct Args {
    pub positional: Vec<String>,
    values: Vec<(String, String)>,
    switches: Vec<String>,
}

impl Args {
    /// Parses `args` against the allowed `switches` and valued `options` (names without `--`).
    pub fn parse(args: impl IntoIterator<Item = String>, switches: &[&str], options: &[&str]) -> Result<Args, String> {
        let mut out = Args::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            let Some(flag) = arg.strip_prefix("--") else {
                out.positional.push(arg);
                continue;
            };
            let (name, inline) = flag.split_once('=').map_or((flag, None), |(name, value)| (name, Some(value.to_string())));
            if switches.contains(&name) && inline.is_none() {
                out.switches.push(name.to_string());
            } else if options.contains(&name) {
                let value = inline.or_else(|| args.next()).ok_or_else(|| format!("--{name} needs a value"))?;
                out.values.push((name.to_string(), value));
            } else {
                return Err(format!("unknown option --{name}"));
            }
        }
        Ok(out)
    }

    /// Whether `--name` was given.
    pub fn has(&self, name: &str) -> bool {
        self.switches.iter().any(|switch| switch == name)
    }

    /// The last value of `--name`.
    pub fn value(&self, name: &str) -> Option<&str> {
        self.values.iter().rev().find(|(flag, _)| flag == name).map(|(_, value)| value.as_str())
    }

    /// Every value of `--name`, in order.
    pub fn values(&self, name: &str) -> Vec<String> {
        self.values.iter().filter(|(flag, _)| flag == name).map(|(_, value)| value.clone()).collect()
    }

    /// The last value of `--name` as a path.
    pub fn path(&self, name: &str) -> Option<PathBuf> {
        self.value(name).map(PathBuf::from)
    }

    /// The last value of `--name` parsed as a number.
    pub fn number(&self, name: &str) -> Result<Option<usize>, String> {
        self.value(name).map(|value| value.parse().map_err(|_| format!("--{name} takes a number, not {value:?}"))).transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::Args;

    #[test]
    fn switches_options_and_positionals() {
        let args = Args::parse(["dark", "--only", "a/b", "--only=c/d", "--compare"].map(String::from), &["compare"], &["only"]).expect("args");
        assert_eq!((args.positional.clone(), args.values("only"), args.has("compare")), (vec!["dark".to_string()], vec!["a/b".to_string(), "c/d".to_string()], true));
        assert!(Args::parse(["--nope".to_string()], &[], &[]).is_err());
    }
}
