# The renderer starts from a fresh synthetic mailbox for each state.
def tap($kind; $id): {method:"ui.click",params:{kind:$kind,id:$id}};
def button($kind;$key): {method:"ui.click",params:{kind:$kind},hitKey:$key};
def key($name): {method:"ui.key",params:{key:$name}};
def shortcut($name): {method:"ui.key",params:{key:$name,command:true}};
def command($name; $params): {method:"engine.execute",params:{command:$name,params:$params}};
def input($text): {method:"ui.text",params:{text:$text}};
def landmark($text): {expectLabel:$text};
def fields($pairs): . + {expectFields:$pairs};
def shows($field;$item): . + {expectItem:{field:$field,item:$item}};
def folder($name): command("folder.select";{folder:$name});
def get_message: command("mail.get";{id:13});
def series: {fixtureEvent:"Team stand-up"};
def invited: {fixtureEvent:"1:1 with Priya"};
def day_events($date): command("calendar.list";{from:$date,to:$date});
def dialog($name): command("ui.dialog"; {name:$name});
def open_module($i): tap("module";$i);
def state($id; $surface; $steps; $assert):
  {id:$id,surface:$surface,steps:$steps,assert:$assert};
def pending($id; $surface): {id:$id,surface:$surface,steps:null};
def reader: tap("message";13);
def settings: [tap("outlookToolbarMenu";0),{click:"Settings"}];
def category_page($slug;$label):
  state("settings-"+$slug; "Open "+$label+" from Settings";
        settings+(if $slug == "system" or $slug == "my-day" then [tap("settingsSearch";0),input($label)] else [] end)+
        [button("settingsCategory";"settings/"+$slug)]; ".ui.backstage and .ui.backstagePage == "+("settings/"+$slug|tojson));
[
 state("inbox";"Read the sanitized project review conversation";[
   {mailboxFixture:"outlook-inbox"},command("mail.select";{id:101}),
   (command("mail.get";{})|fields({subject:"Re: Project review",from:"Morgan Hale <morgan@example.test>",to:"Taylor <studio@example.test>",read:true,attachments:[]})),
   {method:"ui.move",params:{x:100,y:12}},{steps:30}
 ];".view.module == \"mail\" and .selection.messages == [101]"),
 state("new-mail";"Create a message with the keyboard";[shortcut("N")];".composing == true"),
 state("reply";"Reply to the selected conversation";[reader,shortcut("R")];".composing and .beingWritten[0].mode == \"reply\""),
 state("search-results";"Search by typing and submitting a query";[tap("searchBox";0),{method:"ui.text",params:{text:"roadmap"}},key("Enter")];".view.search == \"roadmap\""),
 state("calendar";"Open the calendar from the rail";[open_module(1)];".view.module == \"calendar\""),
 state("calendar-three-day";"Choose Three Day from the calendar view menu";[open_module(1),tap("calendarViewMenu";0),{click:"Three Day"}];
       ".view.module == \"calendar\" and .view.calendar == \"day\" and .view.days == 3"),
 state("calendar-day";"Show the day grid";[open_module(1),tap("calendarViewMenu";0),{click:"Day"}];".view.module == \"calendar\" and .view.calendar == \"day\""),
 state("calendar-work-week";"Show the work week grid";[open_module(1),tap("calendarViewMenu";0),{click:"Work Week"}];
       ".view.module == \"calendar\" and .view.calendar == \"workWeek\""),
 state("calendar-week";"Show the week grid";[open_module(1),tap("calendarViewMenu";0),{click:"Week"}];".view.module == \"calendar\" and .view.calendar == \"week\""),
 state("calendar-month";"Show the month grid";[open_module(1),tap("calendarViewMenu";0),{click:"Month"}];".view.module == \"calendar\" and .view.calendar == \"month\""),
 state("calendar-list";"Show the chronological agenda for this week";[open_module(1),tap("calendarViewMenu";0),{click:"Week"},tap("calendarViewMenu";0),{click:"List"}];
       ".view.module == \"calendar\" and .view.calendar == \"week\" and .view.calendarList == true and any(.items[]; .kind == \"calendarList\")"),
 state("event-details";"Click an event once to read its details";[open_module(1),tap("calendarViewMenu";0),{click:"Week"},tap("event";{fixtureEvent:"Write release notes"})];"any(.items[];.kind==\"eventDetails\") and (.windows|length)==0"),
 state("event-editor";"Open the event editor";[open_module(1),button("ribbon";"calendar.new")];"any(.windows[];.kind==\"newEvent\" and .form==\"event\")"),
 state("people";"Open People from the rail";[open_module(2)];".view.module == \"people\""),
 state("contact-editor";"Open a new contact";[open_module(2),button("ribbon";"people.new")];".dialog == \"contact\""),
 state("tasks";"Open Tasks from the rail";[open_module(3)];".view.module == \"tasks\""),
 state("task-editor";"Open a new task";[open_module(3),button("ribbon";"tasks.new")];".dialog == \"task\""),
 state("customize-toolbar";"Open the toolbar editor from More";[tap("outlookToolbarMenu";0),tap("customizeToolbar";0),landmark("Email Options")];"any(.items[]; .kind == \"toolbarDone\")"),
 state("settings";"Open Settings from the mail toolbar";settings;".ui.backstage and .ui.backstagePage == \"settings\""),
 ([
    ["accounts","Accounts"],["appearance","Appearance"],["notifications","Notifications & Sounds"],
    ["reading","Reading"],["message-list","Message List"],["automatic-replies","Automatic Replies"],
    ["composing","Composing"],["signatures","Signatures"],["rules","Rules"],["junk","Junk"],["calendar","Viewing"],
    ["work-schedule","Work Schedule"],["my-day","My Day"],["system","System"]
 ][] | category_page(.[0];.[1])),
 pending("settings-profiles";"Edit Outlook profiles from Settings"),
 pending("settings-copilot";"Open the Copilot preference page"),
 ([
    ["general","General"],["categories","Categories"],["fonts","Fonts"],["autocorrect","AutoCorrect"],
    ["spelling","Spelling"],["privacy","Privacy"]
 ][] | . as [$slug,$label] | state("settings-"+$slug; "Find "+$label+" in the additional MailCraft preferences";
   settings+[tap("settingsSearch";0),input($label),button("settingsCategory";"settings/"+$slug)];
   ".ui.backstage and .ui.backstagePage == "+("settings/"+$slug|tojson))),
 state("settings-history";"Go back and forward after viewing Reading preferences";
   settings+[button("settingsCategory";"settings/reading"),tap("settingsBack";0),tap("settingsForward";0)];
   ".ui.backstage and .ui.backstagePage == \"settings/reading\""),
 state("account-setup";"Open account setup";[tap("railAddAccount";0)];".dialog == \"account\""),
 state("categories";"Open the category list";[dialog("categories")];".dialog == \"categories\""),
 state("rules";"Open mail rules";[dialog("rules")];".dialog == \"rules\""),
 state("focused-other";"Switch from Focused to Other";[tap("inboxTab";1)];".view.inboxTab == \"other\" and any(.items[];.kind==\"message\")"),
 state("command-search";"Find commands from the toolbar overflow";[tap("outlookToolbarMenu";0),{click:"Search commands"}];".dialog == \"commands\""),
 state("toolbar-overflow";"Open the toolbar overflow and inspect its menu";[tap("outlookToolbarMenu";0),landmark("Search commands")];".view.module == \"mail\""),
 state("folders-hidden";"Collapse the folder pane";[tap("folderPaneHide";0)];".view.folderPane == false"),
 state("folder-navigation";"Select the Archive folder and fold Favorites";[tap("folder";6),tap("folderHeading";0)];".view.folder == 6 and (.ui.collapsedFolders | index(0)!=null)"),
 state("saved-searches";"Expand Saved Searches in the folder pane";[tap("folderHeading";18014398509481984),landmark("No saved searches")];".ui.savedSearchesOpen == true"),
 state("search-suggestions";"Inspect field suggestions while typing";[tap("searchBox";0),input("is:un"),landmark("unread")];".view.module == \"mail\" and .view.search == \"is:un\""),
 state("my-day";"Open My Day from the window header";[tap("myDay";0)];"any(.items[]; .kind == \"myDayPane\")"),
 state("my-day-agenda";"Navigate forward and back in My Day and open a recurring event";[tap("myDay";0),tap("myDayDateNext";0),landmark("Thu, Oct 15"),tap("myDayDatePrevious";0),landmark("Wed, Oct 14"),tap("myDayEvent";series)];"any(.windows[];.kind==\"event\" and (.title|startswith(\"Team stand-up\")))"),
 state("drafts";"Save and reopen a draft";[
   shortcut("N"),command("compose.set";{subject:"QA draft 4711",body:"Synthetic draft body."}),
   command("compose.saveDraft";{}),command("compose.close";{}),folder("drafts"),
   command("view.search";{query:"subject:\"QA draft 4711\""}),command("mail.next";{}),
   command("mail.editDraft";{})];
   ".composing and .beingWritten[0].subject == \"QA draft 4711\""),
 state("forward";"Forward the selected message";[reader,shortcut("F")];".composing and .beingWritten[0].mode == \"forward\""),
 state("unread-list";"Filter the Archive list to unread using the tab";[folder("archive"),tap("listTab";1)];".view.filter == \"unread\""),
 state("draft-discard";"Discard a saved draft";[shortcut("N"),command("compose.set";{subject:"QA discard 4711"}),command("compose.saveDraft";{}),(command("compose.discard";{})|fields({draftDeleted:true}))];".composing == false"),
 state("message-actions";"Flag, archive, undo, delete and restore a message";[
   reader,command("mail.flag";{id:13}),(get_message|fields({flag:"flagged"})),
   command("mail.archive";{id:13}),(get_message|fields({folder:6})),command("edit.undo";{}),(get_message|fields({folder:2})),
   command("mail.delete";{id:13}),(get_message|fields({folder:5})),command("edit.undo";{}),(get_message|fields({folder:2})),reader
 ];".selection.messages|index(13)!=null"),
 state("attachment";"Attach a text file to a draft";[shortcut("N"),command("compose.attach";{name:"notes.txt",mime:"text/plain",data:"bm90ZXM="})];"any(.items[];.kind==\"draftAttachment\")"),
 pending("attachment-preview";"Preview an image or PDF with the native attachment host"),
 state("schedule-send";"Open the scheduled delivery picker";[shortcut("N"),tap("sendOptions";0),{click:"Send Later…"}];".dialog == \"sendLater\""),
 state("invitation";"Tentatively accept the sample invitation without sending";[open_module(1),command("calendar.select";{id:invited}),command("calendar.respond";{id:invited,response:"tentative",send:false}),
   (day_events("2026-10-13")|shows("events";{title:"1:1 with Priya",response:"tentative"}))
 ];".view.module==\"calendar\""),
 state("recurrence";"Edit a recurring series and one occurrence";[open_module(1),
   command("calendar.edit";{id:series,title:"QA weekly sync",scope:"series"}),
   command("calendar.edit";{id:series,title:"QA single occurrence",scope:"occurrence",occurrence:"2026-10-14"}),
   (day_events("2026-10-14")|shows("events";{title:"QA single occurrence"})),
   (day_events("2026-10-15")|shows("events";{title:"QA weekly sync"}))
 ];".view.module==\"calendar\""),
 state("accessibility";"Focus search with the keyboard, type and submit";[shortcut("E"),input("roadmap"),key("Enter")];".view.search==\"roadmap\""),
 state("offline";"Work offline and inspect sync problems";[(command("sync.offline";{value:true})|fields({offline:true})),dialog("syncProblems")];".panel==\"syncProgress\"")
]
