// Keep substitutions local to a single edit. Never persist the transcript.
pub fn correction(before: &str, after: &str) -> Option<(String, String)> {
    let a: Vec<_> = before.split_whitespace().collect();
    let b: Vec<_> = after.split_whitespace().collect();
    let start = a.iter().zip(&b).take_while(|(x,y)| x==y).count();
    let end = a[start..].iter().rev().zip(b[start..].iter().rev()).take_while(|(x,y)| x==y).count();
    let phrase = |words: &[&str]| {
        let delta = &words[start..words.len()-end];
        let s = delta.join(" ");
        let s = s.trim_matches(|c| "،؛؟,.!?…()[]«»:".contains(c));
        ((1..=4).contains(&delta.len()) && !s.is_empty() && s.chars().count() <= 48
          && !s.contains(['|','=']) && s.chars().any(char::is_alphabetic)).then(|| s.to_owned())
    };
    let from = phrase(&a)?;
    let to = phrase(&b)?;
    (from != to).then_some((from,to))
}

pub fn review(text: &str) -> String {
    let mut out = String::new();
    let mut prefix = false;
    for word in text.split_whitespace() {
        let stem = word.trim_end_matches(['.', '،', '؟', '!', ',', '?']);
        let suffix = matches!(stem,"ها"|"های"|"هایی"|"هایم"|"هاش"|"هایمان");
        let verb = ["کن","رو","ریم","گم","گن","گفت","خواه","خوا","تون","توان","شود","شه","شد","بین","دون","دان","نویس","خون","گیر","ده","داد","دادم","فهم","آی","رس","زن","خور","ساز","پرس","ذار","گذر","مون","مان","فرست","بینم","خوام"]
            .iter().any(|root| stem.strip_prefix(root).is_some_and(|ending| matches!(ending,"م"|"ی"|"د"|"یم"|"ید"|"ند"|"ین"|"ن"|"ه"|"")));
        let fa = |c:char| ('آ'..='ی').contains(&c) && c.is_alphabetic();
        let prev_fa = out.chars().next_back().is_some_and(fa);
        if !out.is_empty() {
            if prev_fa && (suffix || (prefix && verb)) {
                out.push('‌');
            } else if !word.starts_with(['،','؟','؛','.',',','!','?',':']) {
                out.push(' ');
            }
        }
        prefix = matches!(word,"می"|"نمی");
        for c in word.chars() {
            let persian = out.chars().next_back().is_some_and(fa);
            out.push(match c {
                ',' if persian => '،',
                '?' if persian => '؟',
                _ => c,
            });
        }
    }
    out
}

#[test]
fn edit_and_review() {
    assert_eq!(correction("از گیت هاب استفاده","از GitHub استفاده"),Some(("گیت هاب".into(),"GitHub".into())));
    assert!(correction("متن","متن تازه").is_none());
    assert_eq!(review("می خواهم , فایل ها را در GitHub ببینم ?"),"می‌خواهم، فایل‌ها را در GitHub ببینم؟");
    assert_eq!(review("Rust 1.82, C++?"),"Rust 1.82, C++?");
}