use std::{collections::HashMap, sync::Arc};
pub const DEFAULT: &str = include_str!("../assets/terms.tsv");
#[derive(Default)]
struct Node {
    next: HashMap<String, Node>,
    value: Option<String>,
}
#[derive(Default)]
struct Index {
    root: Node,
    hints: Vec<String>,
}
#[derive(Clone, Default)]
pub struct Terms(Arc<Index>);
fn norm(s: &str) -> String {
    s.replace('ي', "ی")
        .replace('ك', "ک")
        .replace('‌', "")
        .to_lowercase()
}
impl Terms {
    pub fn parse(data: &str) -> Self {
        let mut index = Index::default();
        for line in data.lines() {
            let Some((aliases, out)) = line.split_once('\t') else {
                continue;
            };
            if out.trim().is_empty() {
                continue;
            }
            for phrase in aliases.split('|') {
                let words: Vec<_> = phrase.split_whitespace().map(norm).collect();
                if words.is_empty() {
                    continue;
                }
                // Bound the acoustic hint graph independently of the display dictionary.
                if index.hints.len() < 48 && words.len() > 1 {
                    index.hints.push(words.join(" "));
                }
                let mut p = &mut index.root;
                for w in words {
                    p = p.next.entry(w).or_default();
                }
                p.value.get_or_insert_with(|| out.trim().to_owned());
            }
        }
        Self(Arc::new(index))
    }
    pub fn phrases(&self) -> Vec<String> {
        self.0.hints.clone()
    }
    pub fn render(&self, s: &str, partial: bool) -> String {
        if self.0.root.next.is_empty() {
            return s.to_owned();
        }
        let words: Vec<_> = s.split_whitespace().collect();
        let edge = |c: char| "،؛؟,.!?…()[]«»:".contains(c);
        let keys: Vec<_> = words.iter().map(|w| norm(w.trim_matches(edge))).collect();
        let mut i = 0;
        let mut output = Vec::new();
        while i < keys.len() {
            let mut p = &self.0.root;
            let mut end = i;
            let mut best = None;
            while end < keys.len() {
                let Some(child) = p.next.get(&keys[end]) else {
                    break;
                };
                p = child;
                end += 1;
                if let Some(value) = &p.value {
                    // A saved correction can also target an existing technical spelling.
                    let mut mapped = &self.0.root;
                    let correction = value.split_whitespace().try_for_each(|word| {
                        mapped = mapped.next.get(&norm(word))?;
                        Some(())
                    }).and_then(|_| mapped.value.as_ref());
                    best = Some((end, correction.unwrap_or(value)));
                }
                if words[end - 1].ends_with(edge) {
                    break;
                }
            }
            if partial
                && end == keys.len()
                && end > i
                && !p.next.is_empty()
                && !words[end - 1].ends_with(edge)
            {
                break;
            }
            if let Some((j, value)) = best {
                let first = words[i];
                let last = words[j - 1];
                let prefix = &first[..first.len() - first.trim_start_matches(edge).len()];
                let suffix = &last[last.trim_end_matches(edge).len()..];
                output.push(format!("{prefix}{value}{suffix}"));
                i = j;
            } else {
                output.push(words[i].to_string());
                i += 1
            }
        }
        output.join(" ")
    }
}
#[test]
fn personal_priority() {
    let t = Terms::parse("گیت هاب\tGitHub\nگیت هاب\tOld\nGitHub\tGitHub.com");
    assert_eq!(t.render("با گیت هاب،", false), "با GitHub.com،");
    assert_eq!(t.phrases()[0], "گیت هاب");
}
#[test]
fn code_mix() {
    let t = Terms::parse(DEFAULT);
    assert_eq!(
        t.render("این ریل تایم و ای پی آی، با پایتون.", false),
        "این real-time و API، با Python."
    );
    assert_eq!(t.render("این ریل", true), "این");
    assert_eq!(t.render("این ریل", false), "این ریل");
    assert_eq!(t.render("راست میگم", false), "راست میگم");
    assert_eq!(t.render("داکر کامپوز", true), "Docker Compose");
}
#[test]
fn every_alias_resolves() {
    let mut outputs = std::collections::HashSet::new();
    let mut forms = std::collections::HashSet::new();
    let terms = Terms::parse(DEFAULT);
    for line in DEFAULT.lines() {
        let (input, out) = line.split_once('\t').unwrap();
        assert!(outputs.insert(out.to_lowercase()), "{out}");
        for alias in input.split('|') {
            assert!(forms.insert(norm(alias)), "{alias}");
            assert_eq!(terms.render(alias, false), out, "{alias}");
        }
    }
    assert!(outputs.len() >= 2000);
    assert!(terms.phrases().len() <= 48);
    let now = std::time::Instant::now();
    for _ in 0..1000 {
        assert_eq!(
            terms.render("با پایتون و گیت هاب این ریل تایم کار می‌کند", false),
            "با Python و GitHub این real-time کار می‌کند"
        );
    }
    println!(
        "{} outputs, {} aliases, 1000 renders {:?}",
        outputs.len(),
        forms.len(),
        now.elapsed()
    );
}
#[test]
fn technical_phrases() {
    let t = Terms::parse(DEFAULT);
    assert_eq!(
        t.render("گیت چک اوت و داکر کامپوز، با جاوا اسکریپت", false),
        "git checkout و Docker Compose، با JavaScript"
    );
    assert_eq!(
        t.render("من امروز در خانه هستم و این کار را انجام دادم", false),
        "من امروز در خانه هستم و این کار را انجام دادم"
    );
    assert_eq!(t.render("ای پی آی و یوز استیت", false), "API و useState");
}
