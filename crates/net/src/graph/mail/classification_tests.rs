// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use mailcraft_model::InboxClass;
use serde_json::json;

use super::*;

#[test]
fn graph_decodes_classification_in_envelopes_and_partial_changes() {
    let id = "AAkALgAAAAAAHYQDEapmEc2byACqAC-EWg0A0000000001AAA=";
    assert!(FIELDS.split(',').any(|name| name == "inferenceClassification"));
    let envelope = json!({"id":id,"receivedDateTime":"2026-10-14T08:00:00Z","inferenceClassification":"other"});
    assert!(matches!(entry_of(&envelope,"F"),Some(Entry::Message(m)) if m.inference_classification == Some(InboxClass::Other)));
    let partial = json!({"id":id,"inferenceClassification":"focused","isRead":false});
    assert!(matches!(entry_of(&partial,"F"),Some(Entry::Classification(remote,InboxClass::Focused,Some(false))) if remote == id));
    assert!(matches!(entry_of(&json!({"id":id,"inferenceClassification":"other"}), "F"), Some(Entry::Classification(_, InboxClass::Other, None))));
    assert!(entry_of(&json!({"id":id,"inferenceClassification":"futureValue"}), "F").is_none());
}
