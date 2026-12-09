// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Synthetic mail transcribed from the sanitized Outlook inbox comparison image.

use mailcraft_model::{Address, Body, FolderKind, InboxClass, Mailbox, Message};

const STUDIO: &str = "studio@example.test";
const MORGAN: &str = "morgan@example.test";
const ORIGINAL: &str = "project-review@studio.example.test";
// The inbox comparison can select this message without relying on folder allocation order.
const REPLY_ID: u64 = 101;

// The reference shows one HTML message with the previous email quoted in its body.
// Paragraph spacing belongs to the message, just as in an imported rich-text email.
const REVIEW: &str = r#"<div style="font-size:14px">
<p>Hi Taylor,</p>
<p style="margin-top:19px">Here are the notes from our review.</p>
<p style="margin-top:20px">The team reviewed the latest designs and agreed on the next steps.</p>
<p style="margin-top:22px">Please bring the updated draft to our next meeting.</p>
<p style="margin-top:65px">We can review the new layout together tomorrow.</p>
<p style="margin-top:58px">Studio design brief</p>
<p style="margin-top:19px">Thanks, Morgan</p>
<hr width="98%">
<p>From: Taylor</p>
<p style="margin-top:10px">Subject: Project review</p>
<p style="margin-top:38px">Hi Morgan,</p>
<p style="margin-top:25px">The new draft is ready for review.</p>
<p style="margin-top:46px">Sent from Outlook for Mac</p>
</div>"#;

pub(super) fn mailbox(now: i64) -> Mailbox {
    let mut mailbox = Mailbox::with_local_account("Taylor", STUDIO);
    let account = mailbox.accounts[0].id;
    let inbox = mailbox.folder_of_kind(account, FolderKind::Inbox).unwrap();
    let sent = mailbox.folder_of_kind(account, FolderKind::Sent).unwrap();
    mailbox.add_folder(account, None, "Conversation History").unwrap();
    mailbox.folder_mut(sent).unwrap().name = "Sent".into();
    for (place, kind) in [FolderKind::Inbox, FolderKind::Sent, FolderKind::Drafts].into_iter().enumerate() {
        let id = mailbox.folder_of_kind(account, kind).unwrap();
        let folder = mailbox.folder_mut(id).unwrap();
        folder.favorite = true;
        folder.favorite_place = Some(place as u32);
    }

    let taylor = Address::new("Taylor", STUDIO);
    let morgan = Address::new("Morgan Hale", MORGAN);
    let subjects = [
        ("Morgan Hale", MORGAN, "Studio notes"),
        ("Casey Reed", "casey@example.test", "Design review"),
        ("Riley Chen", "riley@example.test", "Project update"),
        ("Eden Lee", "eden@example.test", "Upcoming meeting"),
        ("Alex Lane", "alex@example.test", "Friday planning"),
    ];
    // The redacted screenshot repeats the five senders/subjects over the eleven visible
    // rows. Eight are unread in the Inbox. The reading pane shows a separate, read reply.
    for (index, &(sender, email, subject)) in subjects.iter().cycle().take(11).enumerate() {
        let date = now - (index as i64 + 1) * 60;
        mailbox
            .add_message(Message {
                folder: inbox,
                message_id: format!("studio-notes-{}@studio.example.test", index + 1),
                from: Address::new(sender, email),
                to: vec![taylor.clone()],
                subject: subject.into(),
                date,
                received: date,
                read: index >= 8,
                inference_classification: Some(InboxClass::Focused),
                body: Body { text: "Here are the notes for…".into(), html: None },
                ..Default::default()
            })
            .unwrap();
    }

    mailbox
        .add_message(Message {
            id: REPLY_ID,
            folder: inbox,
            message_id: "project-review-reply@studio.example.test".into(),
            in_reply_to: ORIGINAL.into(),
            references: vec![ORIGINAL.into()],
            from: morgan,
            to: vec![taylor],
            subject: "Re: Project review".into(),
            date: now - 3_600,
            received: now - 3_600,
            read: true,
            inference_classification: Some(InboxClass::Focused),
            body: Body { text: String::new(), html: Some(REVIEW.into()) },
            ..Default::default()
        })
        .unwrap();
    mailbox
}
