#[test]
fn site_tokens_match_the_design_tokens() {
    let norm = |s: &str| s.replace("\r\n", "\n");
    assert_eq!(
        norm(include_str!("../site/public/tokens.css")),
        norm(include_str!("../design/tokens.css")),
        "site/public/tokens.css drifted: copy design/tokens.css over it"
    );
}
