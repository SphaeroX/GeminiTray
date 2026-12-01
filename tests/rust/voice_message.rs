use gemini_tray_lib::voice_message::{compose, initial_input, recognized, should_send};

#[test]
fn plain_text_is_trimmed() {
    assert_eq!(compose(None, "  Wie spät ist es?  "), Some("Wie spät ist es?".into()));
}

#[test]
fn prompt_prefix_is_separated_by_a_blank_line() {
    assert_eq!(
        compose(Some("Erkläre kurz:"), "Quantencomputer"),
        Some("Erkläre kurz:\n\nQuantencomputer".into())
    );
}

#[test]
fn empty_prefix_is_ignored() {
    assert_eq!(compose(Some("   "), "Hallo"), Some("Hallo".into()));
}

#[test]
fn empty_parts_are_left_out() {
    assert_eq!(compose(Some("Erkläre kurz:"), "   "), Some("Erkläre kurz:".into()));
    assert_eq!(compose(None, ""), None);
}

#[test]
fn pending_prompt_goes_in_front_of_the_draft() {
    assert_eq!(initial_input(Some("Übersetze:"), "Hallo Welt"), "Übersetze:

Hallo Welt");
    assert_eq!(initial_input(Some("Übersetze:"), ""), "Übersetze:");
    assert_eq!(initial_input(None, "  "), "");
}

#[test]
fn spoken_text_behind_the_prompt_counts_as_recognised() {
    assert!(recognized("Übersetze:", "Übersetze: Dies ist ein Test."));
    assert!(recognized("", "Dies ist ein Test."));
}

#[test]
fn unchanged_or_empty_input_is_not_recognised() {
    assert!(!recognized("Übersetze:", "Übersetze:"));
    // Gemini may change line breaks and spaces of the text that was already there.
    assert!(!recognized("Zeile eins

Zeile zwei", "Zeile eins
Zeile zwei "));
    assert!(!recognized("", "   "));
}

#[test]
fn auto_send_setting_decides() {
    assert!(should_send(true));
    assert!(!should_send(false));
}
