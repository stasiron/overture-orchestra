//! Names of Ollama models: the default tag, and 2O's copies of a model with a larger context
//! (`<base>:<tag>-2o-<N>k`, N = context / 1024), made by `ollama create` after a click.

/// `ollama list` names carry a tag; a name without one means `:latest`.
pub fn full_name(name: &str) -> String {
    let name = name.trim();
    if has_tag(name) {
        name.to_string()
    } else {
        format!("{name}:latest")
    }
}

fn has_tag(name: &str) -> bool {
    name.rsplit('/').next().is_some_and(|n| n.contains(':'))
}

/// Whether `model` is among the downloaded models (`ollama list`).
pub fn is_downloaded(model: &str, downloaded: &[String]) -> bool {
    let want = full_name(model);
    downloaded.iter().any(|d| full_name(d) == want)
}

/// The copy of `base` with `context` tokens: `qwen2.5-coder:14b` → `qwen2.5-coder:14b-2o-32k`.
pub fn variant_name(base: &str, context: u64) -> String {
    format!("{}-2o-{}k", full_name(base), context / 1024)
}

/// The base model of such a copy; `None` for every other name.
pub fn variant_base(name: &str) -> Option<&str> {
    let (base, k) = name.trim().strip_suffix('k')?.rsplit_once("-2o-")?;
    let number = !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit());
    (number && has_tag(base)).then_some(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downloaded_names_match_with_latest_tag() {
        let list = ["qwen3-coder:30b", "llama3.2:latest", "me/tool:1b"].map(String::from);
        assert!(is_downloaded("qwen3-coder:30b", &list));
        assert!(is_downloaded("llama3.2", &list));
        assert!(is_downloaded("me/tool:1b", &list));
        assert!(!is_downloaded("qwen3-coder", &list));
        assert!(!is_downloaded("qwen3-coder:480b", &list));
    }

    #[test]
    fn variant_names_and_back() {
        for (base, context, variant, full) in [
            (
                "qwen2.5-coder:14b",
                32768,
                "qwen2.5-coder:14b-2o-32k",
                "qwen2.5-coder:14b",
            ),
            (
                "llama3.2",
                131072,
                "llama3.2:latest-2o-128k",
                "llama3.2:latest",
            ),
            (
                "host:5000/me/x",
                16384,
                "host:5000/me/x:latest-2o-16k",
                "host:5000/me/x:latest",
            ),
        ] {
            assert_eq!(variant_name(base, context), variant);
            assert_eq!(variant_base(variant), Some(full));
        }
    }

    #[test]
    fn other_names_are_not_variants() {
        for name in [
            "",
            "qwen3:14b",
            "x:7b-2o-k",
            "x:7b-2o-32",
            "x:7b-2o-3xk",
            "x:7b-32k",
            "x-2o-32k",
            "host:5000/x-2o-32k",
            "x-2o-32k:latest",
        ] {
            assert_eq!(variant_base(name), None, "{name}");
        }
    }
}
