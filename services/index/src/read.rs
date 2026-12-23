//! Reading a document to say what it is. Each sort of paper has its own
//! words; the sort whose words are most there wins, and says which they were.

pub struct Sort {
    kind: &'static str,
    /// (words, how much they say it's this)
    signs: &'static [(&'static str, u32)],
}

const ENOUGH: u32 = 5;
const SORTS: [Sort; 9] = [
    Sort { kind: "Invoice", signs: &[("invoice number", 4), ("invoice no", 4), ("invoice", 2), ("amount due", 3), ("total due", 3), ("balance due", 3), ("due date", 2), ("payment terms", 2), ("bill to", 3), ("vat", 1), ("subtotal", 1), ("sort code", 1), ("iban", 1)] },
    Sort { kind: "Receipt", signs: &[("receipt", 3), ("thank you for your purchase", 3), ("payment received", 3), ("paid", 1), ("order number", 2), ("total", 1), ("card ending", 2), ("change due", 2)] },
    Sort { kind: "Contract", signs: &[("agreement", 2), ("hereinafter", 3), ("the parties", 2), ("governing law", 3), ("terminate", 1), ("in witness whereof", 3), ("royalt", 1), ("licensor", 2), ("licensee", 2), ("shall", 1), ("signed", 1)] },
    Sort { kind: "Statement", signs: &[("statement period", 4), ("opening balance", 4), ("closing balance", 4), ("account number", 2), ("statement", 1), ("royalty statement", 5)] },
    Sort { kind: "Manual", signs: &[("user manual", 5), ("user guide", 5), ("owner’s manual", 5), ("owner's manual", 5), ("table of contents", 2), ("troubleshooting", 2), ("firmware", 1), ("getting started", 2), ("specifications", 2)] },
    Sort { kind: "Score", signs: &[("violin", 1), ("viola", 1), ("cello", 1), ("allegro", 2), ("andante", 2), ("legato", 1), ("pizz.", 2), ("arco", 1), ("con sord", 2), ("arr.", 1), ("♩", 3), ("mf", 1), ("tempo primo", 2)] },
    Sort { kind: "Lyrics", signs: &[("[chorus]", 4), ("[verse", 4), ("chorus:", 3), ("verse 1", 3), ("[bridge]", 4), ("chorus", 2)] },
    Sort { kind: "Curriculum Vitae", signs: &[("curriculum vitae", 5), ("work experience", 3), ("education", 1), ("references", 1), ("skills", 1), ("employment", 1)] },
    Sort { kind: "Letter", signs: &[("dear ", 2), ("yours sincerely", 4), ("yours faithfully", 4), ("kind regards", 3), ("best wishes", 2)] },
];

/// The words, whole: "invoiced" isn't "invoice", and "private" has no "vat" in it.
fn has(text: &str, words: &str) -> bool {
    let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    text.match_indices(words).any(|(i, w)| {
        let (first, last) = (w.chars().next().unwrap(), w.chars().last().unwrap());
        (!first.is_alphanumeric() || edge(text[..i].chars().last())) && (!last.is_alphanumeric() || w == "royalt" || edge(text[i + w.len()..].chars().next()))
    })
}

pub fn read(text: &str) -> Option<(&'static str, String)> {
    let t = text.to_lowercase();
    let (score, sort) = SORTS
        .iter()
        .map(|s| (s.signs.iter().filter(|(w, _)| has(&t, w)).map(|(_, n)| n).sum::<u32>(), s))
        .max_by_key(|(n, _)| *n)?;
    if score < ENOUGH {
        return None;
    }
    let mut said: Vec<&(&str, u32)> = sort.signs.iter().filter(|(w, _)| has(&t, w)).collect();
    said.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let said: Vec<String> = said.iter().take(3).map(|(w, _)| format!("“{}”", w.trim())).collect();
    Some((sort.kind, format!("It says {}.", said.join(", "))))
}

/// The amount to pay, from the line that says so.
pub fn amount(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    for words in ["amount due", "total due", "balance due", "grand total", "total"] {
        for (i, l) in lines.iter().enumerate().filter(|(_, l)| has(&l.to_lowercase(), words)) {
            for l in [*l, lines.get(i + 1).copied().unwrap_or("")] {
                if let Some(at) = l.rfind(['£', '$', '€']) {
                    let sign = l[at..].chars().next().unwrap();
                    let n: String = l[at + sign.len_utf8()..].trim_start().chars().take_while(|c| c.is_ascii_digit() || ".,".contains(*c)).collect();
                    let n = n.trim_end_matches(['.', ',']);
                    if !n.is_empty() {
                        return Some(format!("{sign}{n}"));
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_papers_apart() {
        let invoice = "Harbour Strings Ltd\nINVOICE\nInvoice number: 1042\nBill to: K. Shah\nString session, 3 hours\nSubtotal £450.00\nVAT £90.00\nAmount due: £540.00\n";
        let (kind, why) = read(invoice).unwrap();
        assert_eq!(kind, "Invoice");
        assert!(why.contains("“invoice number”"));
        assert_eq!(amount(invoice).as_deref(), Some("£540.00"));
        assert_eq!(read("This Agreement is made between the parties. The Licensor shall… Governing law: England.").unwrap().0, "Contract");
        assert_eq!(read("[Verse 1]\nI walked the line\n[Chorus]\nOh").unwrap().0, "Lyrics");
        assert!(read("Shopping: milk, eggs. I was invoiced privately, elevator music").is_none());
        assert!(read("").is_none());
    }
}
