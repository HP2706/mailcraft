// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Native macOS menu hierarchy observed in Outlook 16.115.1. Items use the same
//! commands, editor and dialogs as their toolbar counterparts.

use super::{Chord, EditKey, HashSet, MailApp, MenuBlock, Own, Row, block};
use Row::{Cmd, Group, Named, Own as O, Sep};

const FILE: &[Row] = &[
    Group(
        tl_later!("New"),
        &[
            Named(tl_later!("Mail"), "mail.new", "{}"),
            Named(tl_later!("Event"), "calendar.new", "{}"),
            Named(tl_later!("Contact"), "people.new", "{}"),
            Named(tl_later!("Folder"), "folder.new", "{}"),
        ],
    ),
    Group(
        tl_later!("Open"),
        &[Named(tl_later!("Shared Mailbox…"), "ui.dialog", r#"{"name":"sharedMailbox"}"#), Named(tl_later!("On My Mac…"), "file.open", "{}")],
    ),
    Sep,
    Cmd("file.save"),
    Named(tl_later!("Save As…"), "file.saveAs", "{}"),
    Sep,
    Group(tl_later!("Folder"), &[Cmd("folder.select"), Named(tl_later!("Properties…"), "folder.properties", "{}")]),
    Sep,
    Cmd("file.import"),
    Group(tl_later!("Export"), &[Cmd("file.exportMessage"), Cmd("file.exportCalendar"), Cmd("file.exportContacts")]),
    Sep,
    Named(tl_later!("Print…"), "file.print", "{}"),
];
const EDIT: &[Row] = &[
    Cmd("compose.undoSend"),
    O(Own::Edit(EditKey::Undo)),
    O(Own::Edit(EditKey::Redo)),
    Sep,
    O(Own::Edit(EditKey::Cut)),
    O(Own::Edit(EditKey::Copy)),
    O(Own::Edit(EditKey::Paste)),
    Named(tl_later!("Clear Formatting"), "format.clear", "{}"),
    Sep,
    O(Own::Edit(EditKey::SelectAll)),
    Sep,
    Cmd("mail.delete"),
    Cmd("folder.empty"),
    Sep,
    Group(
        tl_later!("Find"),
        &[Named(tl_later!("Mail Search"), "view.search", "{}"), Named(tl_later!("Advanced Search…"), "ui.advancedSearch", "{}")],
    ),
];
const VIEW: &[Row] = &[
    Group(tl_later!("Go To"), &[Cmd("view.mail"), Cmd("view.calendar"), Cmd("view.people")]),
    Sep,
    Group(
        tl_later!("Display Density"),
        &[Named(tl_later!("Compact"), "view.density", r#"{"value":true}"#), Named(tl_later!("Roomy"), "view.density", r#"{"value":false}"#)],
    ),
    Named(tl_later!("Show as Conversations"), "view.conversations", "{}"),
    Named(tl_later!("Switch to Focused"), "view.inboxTab", r#"{"value":"focused"}"#),
    Named(tl_later!("Switch to Other"), "view.inboxTab", r#"{"value":"other"}"#),
    Sep,
    Group(
        tl_later!("Reading Pane"),
        &[
            Named(tl_later!("Right"), "view.readingPane", r#"{"value":"right"}"#),
            Named(tl_later!("Below"), "view.readingPane", r#"{"value":"bottom"}"#),
            Named(tl_later!("Hidden"), "view.readingPane", r#"{"value":"off"}"#),
        ],
    ),
    Sep,
    Named(tl_later!("Sidebar"), "view.folderPane", "{}"),
    Named(tl_later!("Task Pane"), "ui.myDay", "{}"),
];
const MESSAGE: &[Row] = &[
    Cmd("mail.reply"),
    Cmd("mail.replyAll"),
    Cmd("mail.forward"),
    Cmd("mail.forwardAsAttachment"),
    Cmd("mail.resend"),
    Sep,
    Group(tl_later!("Create"), &[Named(tl_later!("Appointment"), "calendar.new", "{}"), Named(tl_later!("Meeting"), "calendar.newMeeting", "{}")]),
    Sep,
    Named(tl_later!("Toggle Unread"), "mail.toggleRead", "{}"),
    Cmd("mail.markAllRead"),
    Sep,
    Cmd("mail.findRelated"),
    Named(tl_later!("Add Sender to Contacts"), "people.fromMessage", "{}"),
    Sep,
    Group(
        tl_later!("Categorize"),
        &[
            Named(tl_later!("Clear All"), "mail.clearCategories", "{}"),
            Named(tl_later!("Manage Categories"), "ui.dialog", r#"{"name":"categories"}"#),
        ],
    ),
    Sep,
    Named(tl_later!("Block"), "junk.blockSender", "{}"),
    Sep,
    Cmd("mail.archive"),
    Group(tl_later!("Move"), &[Named(tl_later!("Choose Folder…"), "mail.move", "{}"), Named(tl_later!("Copy to Folder…"), "mail.copy", "{}")]),
    Group(tl_later!("Rules"), &[Named(tl_later!("Edit Rules…"), "ui.dialog", r#"{"name":"rules"}"#)]),
];
const FORMAT: &[Row] = &[
    Group(
        tl_later!("Alignment"),
        &[
            Named(tl_later!("Left"), "format.align", r#"{"value":"left"}"#),
            Named(tl_later!("Centered"), "format.align", r#"{"value":"center"}"#),
            Named(tl_later!("Right"), "format.align", r#"{"value":"right"}"#),
        ],
    ),
    Sep,
    Named(tl_later!("Numbered List"), "format.numbering", "{}"),
    Named(tl_later!("Bulleted List"), "format.bullets", "{}"),
    Sep,
    Cmd("format.indent"),
    Cmd("format.outdent"),
    Sep,
    Group(tl_later!("Zoom"), &[Cmd("view.zoomIn"), Cmd("view.zoomOut"), Cmd("view.zoomReset")]),
];
const PROFILES: &[Row] = &[Cmd("view.allAccounts")];
const TOOLS: &[Row] = &[
    Named(tl_later!("Sync"), "sync.request", "{}"),
    Sep,
    Named(tl_later!("Automatic Replies…"), "ui.backstage", r#"{"page":"settings/automatic-replies","value":true}"#),
    Sep,
    Named(tl_later!("Rules…"), "ui.dialog", r#"{"name":"rules"}"#),
    Named(tl_later!("Junk Email Preferences"), "ui.backstage", r#"{"page":"settings/junk","value":true}"#),
    Sep,
    Named(tl_later!("Accounts…"), "ui.backstage", r#"{"page":"settings/accounts","value":true}"#),
];
const HELP: &[Row] = &[O(Own::HelpTab), Named(tl_later!("Feedback"), "ui.reportProblem", "{}")];

pub(super) fn menus(app: &MailApp, taken: &mut HashSet<Chord>) -> Vec<MenuBlock> {
    [
        (tl_later!("File"), FILE),
        (tl_later!("Edit"), EDIT),
        (tl_later!("View"), VIEW),
        (tl_later!("Message"), MESSAGE),
        (tl_later!("Format"), FORMAT),
        (tl_later!("Profiles"), PROFILES),
        (tl_later!("Tools"), TOOLS),
        (tl_later!("Help"), HELP),
    ]
    .into_iter()
    .map(|(title, rows)| block(app, tl!(title), rows, taken))
    .collect()
}
