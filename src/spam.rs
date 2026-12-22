//! The business-funding offers strangers text: loans, lines of credit and
//! "funding", often addressed to "Matthew" at "Position Development".

/// Phrases only a funding offer uses.
const OFFERS: &[&str] = &[
    "business funding",
    "business funds",
    "business financing",
    "business loan",
    "business loans",
    "business capital",
    "business credit line",
    "business line of credit",
    "business lines of credit",
    "business loc",
    "fund your business",
    "fund your company",
    "funding for your business",
    "funding options",
    "funding approved",
    "financing approved",
    "fund you",
    "working capital",
    "merchant cash",
    "revenue based",
    "revenue-based",
    "same day funding",
    "same-day funding",
    "same day approvals",
    "approvals same day",
    "raise capital",
    "raising capital",
    "payback",
];

/// Words of lending, which an offer pairs with an ask or a wrong name.
const LENDING: &[&str] = &[
    "funding",
    "funded",
    "financing",
    "loan",
    "loans",
    "lender",
    "lenders",
    "lending",
    "capital",
    "loc",
    "locs",
    "sba",
    "mca",
    "mcas",
    "line of credit",
    "lines of credit",
    "credit line",
    "credit lines",
    "underwriting",
    "underwriter",
    "funder",
    "repayment",
    "pre-approved",
    "pre-qualify",
];

/// Asks for an email address, an amount or a reply.
const ASKS: &[&str] = &[
    "what's your email",
    "whats your email",
    "what is your email",
    "best email",
    "good email",
    "your email for",
    "send your email",
    "send me your email",
    "may i email",
    "can i email",
    "may i send you an email",
    "where can i send",
    "reply with",
    "reply w/",
    "reply yes",
    "reply to hear",
    "how much",
    "what amount",
    "what dollar",
    "what size",
    "could you use",
];

/// The name these offers are addressed to, and his company.
const NAMES: &[&str] = &["matthew", "matt"];
const GREETINGS: &[&str] = &["hi", "hey", "hello", "dear"];
const COMPANY: &str = "position development";

/// Whether `text` reads as an unsolicited offer of business funding.
pub fn is_funding_offer(text: &str) -> bool {
    let t = normalize(text);
    let any = |phrases: &[&str]| phrases.iter().any(|p| contains_phrase(&t, p));
    let (lending, asks) = (any(LENDING), any(ASKS));
    any(OFFERS) || (lending && asks) || ((lending || asks) && aimed_at_matthew(&t))
}

/// The text opens with one of [`NAMES`], greets it ("hi matthew"), or names
/// [`COMPANY`].
fn aimed_at_matthew(t: &str) -> bool {
    contains_phrase(t, COMPANY)
        || NAMES.iter().any(|name| {
            t.strip_prefix(name).is_some_and(|rest| !rest.starts_with(char::is_alphanumeric))
                || GREETINGS.iter().any(|g| contains_phrase(t, &format!("{g} {name}")))
        })
}

/// Lowercased, with typographic apostrophes straightened and whitespace runs
/// collapsed to one space.
fn normalize(text: &str) -> String {
    let lower = text.to_lowercase().replace(['\u{2019}', '\u{2018}'], "'");
    lower.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `phrase` occurs in `text` as whole words.
fn contains_phrase(text: &str, phrase: &str) -> bool {
    text.match_indices(phrase).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + phrase.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn funding_offers() {
        for text in [
            "Jordan here with Great Funding. Christmas bet - hate my offer, I'll never text you again. Love it, funded. One shot - what's your email?",
            "Hey Matthew Its Deborah :) We can fund you 100,000 today, no brokers and no fees! What's your best email?",
            "Matthew, I have 2 options One 233k at 3,080 a wk for 90 weeks Two 450k at 5,950 a wk for 90 weeks What works better & what\u{2019}s the best email for you?",
            "We are holding 100K in capital for Position Development   minimale interest rate  Yes or No? ",
            "Hey, it's the end of the year. Approvals & Terms are at their peak, with same day Approvals. What amount is needed for your business at this time?",
            "Hi, It's Edward Blake I'm the head lender at Select NY. i can get you a line of credit today up to 36 months unsecured. Reply with an amount to get started.",
        ] {
            assert!(is_funding_offer(text), "{text}");
        }
    }

    #[test]
    fn not_funding_offers() {
        for text in [
            // Lending without an ask.
            "Congrats on your Rocket Mortgage approval! I'm Youssef, your Home Loan Expert, and we need to chat about your home loan. When do you have 10 minutes?",
            "These positions of leadership can help decide which candidates and initiatives get support and funding. Are you interested?",
            // The company, with neither.
            "552-550 is your Stripe verification code to use your payment info with Position Development.",
            // A Matt introducing himself, not addressed.
            "Hi, this is Matt from the bike shop, how much air do you want in the tires?",
            // Only whole words count: "crossbars" holds no "sba".
            "Did they take the crossbars off? How much was it?",
            "How much should we give school mutual aid fund",
        ] {
            assert!(!is_funding_offer(text), "{text}");
        }
    }
}
