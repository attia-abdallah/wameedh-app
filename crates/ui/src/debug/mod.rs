//! Debug pages: an address like `#wm-archive-ar-day-phone` opens one screen in one state,
//! with sample data, to compare it with Figma. Debug builds only.
//!
//! A new page is an `address:` line (tools/addresses.py lists them at /addresses.html) and
//! an `asked.state("#name-", "first state")`; the endings (language, theme, phone) are read
//! here for every page. Pages that need more than their screen's own preview get a function
//! in a file of their own.

mod account;
mod achievements;
mod badges;
mod calendar;
mod club;
mod inactive;
mod learning;
mod meetings;
mod member_works;
mod members;
mod news;
mod project_space;
mod projects;
mod recap;
pub mod rich_text;
pub use badges::{had as badges_had, marks as badge_marks};
pub use inactive::came_sample;
mod tickets;

use leptos::prelude::*;
use wameedh_core::Lang;

use crate::app::Ui;
use crate::prefs::Theme;
use crate::screens::alumni::Alumni;
use crate::screens::first_opening::FirstOpening;
use crate::screens::launch::Launch;
use crate::screens::not_found::NotFound;
use crate::session::Account;

/// The address the app was opened with.
struct Asked(String, Ui);

impl Asked {
    /// The state asked for when the address starts with `name` (`first` when it names none),
    /// after setting the language, the theme and the phone frame its endings ask for.
    /// Unknown endings are ignored: some pages read more themselves (`-qr`, `-open`).
    fn state(&self, name: &str, first: &str) -> Option<String> {
        let mut parts = self.0.strip_prefix(name)?.split('-');
        let state = parts.next().unwrap_or(first).to_string();
        for part in parts {
            match part {
                "day" => self.1.theme.set(Theme::Frostlight),
                "phone" => frame("phone"),
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        self.1.lang.set(l)
                    }
                }
            }
        }
        Some(state)
    }
}

fn frame(name: &str) {
    if let Some(b) = document().body() {
        let _ = b.set_attribute("data-frame", name);
    }
}

fn shown(page: impl IntoView + 'static) -> Option<AnyView> {
    Some(view! { <main id="app">{page}</main> }.into_any())
}

/// "-open" in the address opens the first filter or Select, to compare the choice menu with
/// P0.30 "filter open".
fn open_first_choice() {
    set_timeout(
        || {
            if let Some(el) = document()
                .query_selector(".people-filter, .field-select")
                .ok()
                .flatten()
                .and_then(|e| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(e).ok())
            {
                el.click();
            }
        },
        std::time::Duration::from_millis(400),
    );
}

/// The debug page the address asks for, if it asks for one.
pub fn page(ui: Ui, account: Account) -> Option<AnyView> {
    let asked = Asked(window().location().hash().ok()?, ui);
    if asked.0.contains("-open") {
        open_first_choice();
    }
    // address: #gallery | Controls | Every shared control from the Figma Components page, side by side | lang day
    if asked.state("#gallery", "").is_some() {
        return shown(view! { <crate::gallery::Gallery /> });
    }
    // address: #first | P0.02 First opening | Language, the terms tick and Continue, as on the very first start | lang day phone
    // `#first` (debug builds) opens P0.02 straight away; `#first-ar-day` and the like
    // pick the language and theme, and `-phone` the 393 wide frame.
    if asked.state("#first", "").is_some() {
        return shown(
            view! { <FirstOpening on_done=Callback::new(|_| ()) on_terms=Callback::new(|_| ()) /> },
        );
    }
    // address: #shell-{full,visitor,account,scrolled,loading,offline} | P0.04 Phone shell | The frame every tab sits in, with Figma's sample rows | lang day phone
    // `#shell-offline-ar-day-phone` (debug builds) opens a P0.04 state with Figma's samples.
    if let Some(state) = asked.state("#shell-", "full") {
        let room = state == "scrolled";
        return Some(view! { <main id="app" class:shell-scroll-room=room><crate::gallery::ShellPreview state=state /></main> }.into_any());
    }
    // address: #palette-{full,recent,none,searching,offline} | P0.06 Command palette | Ctrl K over the PC shell, with Figma's sample results | lang day
    if let Some(state) = asked.state("#palette-", "full") {
        return shown(view! { <crate::gallery::PalettePreview state=state /> });
    }
    // address: #pcshell-{full,empty,collapsed,hover,loading,offline} | P0.05 PC shell | The sidebar and a list with its inspector, with Figma's sample rows; hover is the folded sidebar hovered (bulb turned toggle) | lang day
    if let Some(state) = asked.state("#pcshell-", "full") {
        return shown(view! { <crate::gallery::PcShellPreview state=state /> });
    }
    // address: #iphone-{full,loading} | P0.07 Web shell | The web on iPhone in Safari: Me with the Add to Home Screen card, the tab bar above Safari's bar | lang day
    if let Some(state) = asked.state("#iphone-", "full") {
        frame("iphone");
        return shown(view! { <crate::gallery::IphonePreview state=state /> });
    }
    // address: #web-{full,loading,offline} | P0.07 Web shell | Nothing picked yet: the list alone in a wide browser (the same state opens the desktop app) | lang day
    if let Some(state) = asked.state("#web-", "full") {
        return shown(view! { <crate::gallery::PcShellPreview state=format!("alone-{state}") /> });
    }
    // address: #signup-{full,empty,taken,short,long,sending,offline,live,notsent} | P0.11 Create an account | Figma's sample answers; `live` sends to the Supabase project baked into the build and logs the answer | lang day phone
    if let Some(state) = asked.state("#signup-", "full") {
        return Some(account::sign_up(ui, state));
    }
    // address: #profile-{full,partly,taken,phonetaken,phoneformat,apply,end,saving,notsaved,offline,photo,uploading,big,type,failed,notigee,more,moresending,morefailed,morelocked,live}[-ar|-fr][-day][-phone] | P0.13 Complete your profile | Figma's sample answers for each state; `end` opens scrolled to the end; `live` reads and saves the signed-in account | lang day phone
    if let Some(state) = asked.state("#profile-", "full") {
        return Some(account::complete_profile(ui, account, state));
    }
    // address: #edit-{full,saving,saved,error,offline,long,contact,instagram,linkedin,github,refused,club,clubchange,clubfailed}[-ar|-fr][-day][-phone] | P0.19 Edit profile | Figma's sample profile in each state; contact, instagram, linkedin, github and refused open scrolled to Contact | lang day phone
    if let Some(state) = asked.state("#edit-", "full") {
        return Some(account::edit_profile(ui, state));
    }
    // address: #standing-{suspended,ended,closed,bare,open}[-ar|-fr][-day][-phone] | P0.22 Session ended or suspended | Figma's samples; bare is a closed account known only as closed, open is a suspension with no end | lang day phone
    if let Some(state) = asked.state("#standing-", "suspended") {
        return Some(account::standing(ui, state));
    }
    // address: #delete-{full,typed,sending,notsent,code,wrong,expired,many,deleting,error,deleted,email}[-ar|-fr][-day][-phone] | P0.21 Delete account | Figma's sample (username amina.bk); typed has it typed, code and after have the code entered, email is an account without a username | lang day phone
    if let Some(state) = asked.state("#delete-", "full") {
        return Some(account::delete_account(state));
    }
    // address: #settings-{full,signing,offline,visitor,undo,notsaved}[-ar|-fr][-day][-phone] | P0.20 Settings | Signed in as Figma's sample (visitor: without Notifications and Log out); signing opens the Log out sheet | lang day phone
    if let Some(state) = asked.state("#settings-", "full") {
        return Some(account::settings(state));
    }
    // address: #me-{visitor,account,partial,loading,offline,error,long,full}[-qr][-ar|-fr][-day][-phone] | P0.17 Me | The visitor's Me, or Me signed in with Figma's sample profile in each state (full: a member, with the card; -qr opens its QR full screen on PC); Log in and Create an account open from it | lang day phone
    // address: #card-{full,back,loading,offline,long}[-ar|-fr][-day][-phone] | P0.18 Member card | Figma's sample card on the phone screen | lang day phone
    for (name, is_card) in [("#me-", false), ("#card-", true)] {
        if let Some(state) = asked.state(name, "visitor") {
            if is_card && state == "back" {
                provide_context(crate::screens::member_card::TurnedOver);
            }
            return Some(account::me(ui, account, state, is_card));
        }
    }
    // address: #inv-{full,closed,nolent,nophoto,photo,uploading,stopped,big,wrong,removed,notremoved,notsaved,lent,more,grid,search,low,nothing,nomatch,loading,error,offline,none,added,gone,notgone,nophotosent,justlent,pardoned,long,fields,export,exportfailed,exportleave,view}[-ar|-fr][-day][-phone] | P9.01 Inventory | Figma's sample items in each state; `view` is for someone who only sees the inventory | lang day phone
    if let Some(state) = asked.state("#inv-", "full") {
        return shown(
            view! { <crate::screens::logistics_inventory::InventoryPreview state=state /> },
        );
    }
    // address: #it-{full,nolent,bare,fields,writeoff,writefew,writeall,noreason,writtenoff,notsaved,addmore,added,notadded,photo,menu,loading,error,gone,historyloading,historyerror,historycorrected,correct,correctnone,correctgone,correctnot,offline,long,live,view}[-ar|-fr][-day][-phone] | P9.02 Item | Figma's sample items on their own page; `live` is without lending and loans, `view` for someone who only sees | lang day phone
    if let Some(state) = asked.state("#it-", "full") {
        return shown(view! { <crate::screens::logistics_item::ItemPreview state=state /> });
    }
    // address: #sf-{choose,notread,noname,toomany,reading,new,to,apart,out,full,adding,notsaved,changed,offline,added,photos,notsent,found,undo,stuck,written,undone,long}[-ar|-fr][-day][-phone] | P9.10 Add from a file | Figma's stock-2026.xlsx, checked as a real one is; `full` has all of its rows, `found` is its page from an item's history | lang day phone
    if let Some(state) = asked.state("#sf-", "choose") {
        return shown(view! { <crate::screens::logistics_file::FilePreview state=state /> });
    }
    // address: #itf-{new,filled,uploading,big,wrong,stopped,noname,there,own,kinds,names,order,category,newcategory,categorythere,newfield,codetaken,fewer,edit,saving,notsaved,other,remove}[-ar|-fr][-day][-phone] | P9.03 New or edit item | Figma's Arduino Uno in the form, over the inventory on PC | lang day phone
    if let Some(state) = asked.state("#itf-", "new") {
        return shown(view! { <crate::screens::logistics_form::ItemFormPreview state=state /> });
    }
    // address: #cat-{full,rename,merge,merged,notmerged,add,noname,nametaken,codetaken,notsaved,empty,options,none,loading,error,offline,live,view}[-ar|-fr][-day][-phone] | P9.08 Categories | Figma's categories; `options` is a phone's sheet, `live` is without the loans | lang day phone
    if let Some(state) = asked.state("#cat-", "full") {
        return shown(
            view! { <crate::screens::logistics_categories::CategoriesPreview state=state /> },
        );
    }
    // address: #le-{team,person,who,noaccount,noname,nobody,more,for,day,lentday,lenton,early,add,addwrong,addnothing,saving,notsaved,lent}[-ar|-fr][-day][-phone] | P9.04 Lend | Figma's loan to Team Volt, over the inventory on PC | lang day phone
    if let Some(state) = asked.state("#le-", "team") {
        return shown(view! { <crate::screens::logistics_lend::LendPreview state=state /> });
    }
    // address: #ba-{none,tick,count,one,happened,pardon,pardonnone,saving,notsaved,fewer,more,back,pardoned}[-ar|-fr][-day][-phone] | P9.05 Take back | Team Volt's loan, over the loans on PC; `back` and `pardoned` are after | lang day phone
    if let Some(state) = asked.state("#ba-", "tick") {
        return shown(view! { <crate::screens::logistics_back::BackPreview state=state /> });
    }
    // address: #lo-{out,search,nothing,history,historyloading,historyerror,historycorrected,correct,correctnone,correctgone,correctnot,nomoves,never,more,none,noneview,loading,error,offline,view,back,export,historyexport}[-ar|-fr][-day][-phone] | P9.06 Loans | Figma's loans; `view` is for someone who only sees | lang day phone
    if let Some(state) = asked.state("#lo-", "out") {
        return shown(view! { <crate::screens::logistics_loans::LoansPreview state=state /> });
    }
    // address: #bo-{team,person,remind,reminded,noaccount,receipt,link,linked,linknobody,notlinked,back,view,loading,error}[-ar|-fr][-day][-phone] | P9.07 Borrower | Team Volt, Karim Bouzid, or Ilyes Hamdi without an account | lang day phone
    if let Some(state) = asked.state("#bo-", "team") {
        return shown(
            view! { <crate::screens::logistics_borrower::BorrowerPreview state=state /> },
        );
    }
    // address: #pc-{member,counts,list,note,nothing,nomatch,loading,error,offline,none,manage,managelist,managenone,manageoffline,one,add,added,noname,notsaved,removed,who,whoone}[-ar|-fr][-day][-phone] | P9.11 Public components | Figma's ten; `counts` is with the power, `manage` where the list is changed | lang day phone
    if let Some(state) = asked.state("#pc-", "member") {
        return shown(view! { <crate::screens::components::ComponentsPreview state=state /> });
    }
    // address: #ml-{full,nolinks,none,loading,error}[-ar|-fr][-day][-phone] | P9.09 My loans | one of his own and his team's | lang day phone
    if let Some(state) = asked.state("#ml-", "full") {
        return shown(view! { <crate::screens::my_loans::MyLoansPreview state=state /> });
    }
    // address: #audit-{full,loading,empty,error,entry,attendance}[-ar|-fr][-day][-phone] | P0.39 Audit log | entries like Figma's (34:5068) | lang day phone
    if let Some(state) = asked.state("#audit-", "full") {
        return shown(view! { <crate::screens::audit::AuditPreview state=state /> });
    }
    // address: #applications-{full,tosend,empty,nomatch,loading,error,offline,readonly,long,one,flagged,decided,notes,filenotopened,notsaved,several,none,accepting,notaccepted,done,decline,add,addfound,addpicked,addform,addalready,added,addedone,table,tablenone,tableempty,filter,filtered}[-ar|-fr][-day][-phone] | P2.02 Applications, P2.03 An applicant, P2.04 Accept, waiting list, decline | Figma's 61 for Embedded Systems (78:320, 78:508) | lang day phone
    if let Some(state) = asked.state("#applications-", "full") {
        return shown(view! { <crate::screens::applications::ApplicationsPreview state=state /> });
    }
    // address: #results-{full,waiting,declined,own,message,preview,sending,sent,failed,limit,rest,nothold,view,notsent,notsaved,empty,loading,error,offline}[-ar|-fr][-day][-phone] | P2.19 Results to send | Figma's 45 decided for Embedded Systems (391:56228, 391:60170) | lang day phone
    if let Some(state) = asked.state("#results-", "full") {
        return shown(view! { <crate::screens::results::ResultsPreview state=state /> });
    }
    // address: #groups-{full,menu,moved,leftout,notsaved,readonly,long,nobody,loading,error,offline,teams,teamsreadonly,team,newteam,noteams,split,remove}[-ar|-fr][-day][-phone] | P2.05 Groups and teams | Figma's groups of Embedded Systems (769:792203, 769:792595, 83:11283) | lang day phone
    if let Some(state) = asked.state("#groups-", "full") {
        return shown(view! { <crate::screens::groups::GroupsPreview state=state /> });
    }
    // address: #door-{list,none,loading,error}[-ar|-fr][-day][-phone] | Check-in, in Manage | workshops with their next session | lang day phone
    if let Some(state) = asked.state("#door-", "list") {
        return shown(view! { <crate::screens::door::DoorListPreview state=state /> });
    }
    // address: #message-{full,picked,loading,error,empty,sent,readonly,one,untold,sending,notsent,nobody,offline}[-ar|-fr][-day][-phone] | P2.09 Message | Figma's three not checked in yet (80:831, 142:53342) | lang day phone
    if let Some(state) = asked.state("#message-", "full") {
        return shown(view! { <crate::screens::messages::MessagesPreview state=state /> });
    }
    // address: #reminders-{full,off,readonly,nobody,over,sending,sent,notsent,offline,loading,error}[-ar|-fr][-day][-phone] | P2.10 Reminders | Figma's session 1 (80:882, 142:53502) | lang day phone
    if let Some(state) = asked.state("#reminders-", "full") {
        return shown(view! { <crate::screens::reminders::RemindersPreview state=state /> });
    }
    // address: #reminder-{full,answered,cant,offline,kept,notsaved,late,loading,error}[-ar|-fr][-day][-phone] | P2.11 Reminder | the sheet of Embedded Systems, tomorrow (80:922, 453:275653) | lang day phone
    if let Some(state) = asked.state("#reminder-", "full") {
        return shown(view! { <crate::screens::reminders::ReminderSheetPreview state=state /> });
    }
    // address: #coming-{full,ask,freeing,freed,freednobody,free,letting,in,inover,notfreed,notin,nobody,over,readonly,offline,loading,error}[-ar|-fr][-day][-phone] | P2.12 Who's coming | Figma's session 1 (80:985, 142:53653) | lang day phone
    if let Some(state) = asked.state("#coming-", "full") {
        return shown(view! { <crate::screens::coming::ComingPreview state=state /> });
    }
    // address: #activity-{full,loading,error,empty,every,older,oldererror,reading,offline}[-ar|-fr][-day][-phone] | P2.17 Activity | Figma's Embedded Systems (80:1540, 142:53956) | lang day phone
    if let Some(state) = asked.state("#activity-", "full") {
        return shown(view! { <crate::screens::activity::ActivityPreview state=state /> });
    }
    // address: #email-{full,filter,file,uploading,toobig,stopped,sending,going,sent,limit,refused,before,notsent,nobody,empty,loading,error,offline}[-ar|-fr][-day][-phone] | P2.18 Email people | Figma's groups are out (85:3009, 85:3144) | lang day phone
    if let Some(state) = asked.state("#email-", "full") {
        return shown(view! { <crate::screens::email_people::EmailPreview state=state /> });
    }
    // address: #wteam-{full,add,notfound,person,own,leader,nopowers,remove,notremoved,notsaved,empty,readonly,offline,loading,error}[-ar|-fr][-day][-phone] | P2.13 Workshop team | Figma's four of Embedded Systems (80:1035, 457:37716) | lang day phone
    if let Some(state) = asked.state("#wteam-", "full") {
        return shown(view! { <crate::screens::workshop_team::TeamPreview state=state /> });
    }
    // address: #scan-{full,in,already,not,unknown,notlisted,offline,notsent,starting,blocked,missing,groups,for,other,loading,error,nosession}[-ar|-fr][-day][-phone] | P2.06 Scanner | Figma's Embedded Systems, 14 of 24 in (79:770, 147:17841), without a camera | lang day phone
    if let Some(state) = asked.state("#scan-", "full") {
        return shown(view! { <crate::screens::scanner::ScannerPreview state=state /> });
    }
    // address: #hand-{full,list,reason,nomatch,looking,in,offline,menu,nobody,loading,error}[-ar|-fr][-day][-phone] | P2.07 Check in by hand | Figma's two Aminas (79:995, 142:53018) | lang day phone
    if let Some(state) = asked.state("#hand-", "full") {
        return shown(view! { <crate::screens::check_in::CheckInPreview state=state /> });
    }
    // address: #attendance-{full,sync,during,before,menu,reason,readonly,nobody,nosession,loading,error}[-ar|-fr][-day][-phone] | P2.08 Attendance | Figma's 24 accepted (79:1065, 142:53169) | lang day phone
    if let Some(state) = asked.state("#attendance-", "full") {
        return shown(view! { <crate::screens::attendance::AttendancePreview state=state /> });
    }
    // address: #managed-{full,editonly,none,ended,loading,error,offline}[-ar|-fr][-day][-phone] | P2.01 A published workshop | Figma's Embedded Systems (78:203, 142:52871); the other tools' rows come with them | lang day phone
    if let Some(state) = asked.state("#managed-", "full") {
        return shown(view! { <crate::screens::workshop_manage::ManagePreview state=state /> });
    }
    // address: #certdesign-{full,colour,qr,nocheck,noname,text,uploaded,standard,upload,uploading,wrong,large,nota4,stopped,notsaved,readonly,none,loading,error,new,newuploaded,alone,shared}[-ar|-fr][-day][-phone] | P4.01 Certificate design | Figma's editor for Python for engineers (113:9895, 119:20557, 125:23429, 113:10356, 113:11616) | lang day phone
    if let Some(state) = asked.state("#certdesign-", "full") {
        return shown(view! {
            <crate::screens::certificate_design::CertificateDesignPreview state=state />
        });
    }
    // address: #cc-{teams,team,noteams,full,one,held,confirmed,changed,withdraw,select,confirming,done,notconfirmed,pdfs,organisers,organisersdone,nobody,nothing,readonly,confirmonly,add,addno,addalready,loading,error,offline}[-ar|-fr][-day][-phone] | P4.02 Certificates to confirm, P4.04 Organiser certificates | Figma's Embedded Systems (106:774, 113:13047, 114:8093, 106:1299, 108:3312) | lang day phone
    if let Some(state) = asked.state("#cc-", "full") {
        return shown(view! {
            <crate::screens::certificates_confirm_sample::Preview state=state />
        });
    }
    // address: #mc-{full,flash,reveal,revealcopied,revealoffline,list,updated,downloading,notdownloaded,copied,none,loading,error,offline,ask,asknone,askmissing,askpicture,asksending,askunsent}[-ar|-fr][-day][-phone] | P4.06 My certificates, P4.05 Reveal and the feedback before it | Figma's two (114:7024, 108:3009), the reveal (108:2640, 108:2655, 114:8821), the form (316:192590, 316:192741) | lang day phone
    if let Some(state) = asked.state("#mc-", "full") {
        return shown(
            view! { <crate::screens::my_certificates::MyCertificatesPreview state=state /> },
        );
    }
    // address: #ckp-{all,allsaved,one,own,saving,saved,notsaved,wrongrepo,sending,readonly,offline,loading,error}[-ar|-fr][-day][-phone] | P4.08 What the check page shows | Figma's Sara (120:20759, 120:20833, 120:20900) | lang day phone
    if let Some(state) = asked.state("#ckp-", "one") {
        return shown(view! { <crate::screens::check_setup::Preview state=state /> });
    }
    // address: #check-{full,project,onitsown,team,owndesign,ask,unknown,withdrawn,loading,error}[-ar|-fr][-day][-phone] | P4.07 The check page | Figma's certificate (104:4623, 113:17699) | lang day phone
    if let Some(state) = asked.state("#check-", "full") {
        return shown(view! { <crate::screens::check_page::CheckPreview state=state /> });
    }
    // address: #one-{fit,editcolour,editremoved,fitsaving,fitsaved,fitgiven,fitnotsaved,fitnoname,fitloading,fiterror,edit,editstandard,edittext,editline,editsaving,editsaved,editnotsaved,editnoname,editreadonly,editoffline,editloading,editerror}[-ar|-fr][-day][-phone] | P4.03 Fit a name, P4.09 Edit one certificate | Figma's long name (107:2340, 107:2728) and Sara's (113:16798, 457:40624) | lang day phone
    if let Some(state) = asked.state("#one-", "fit") {
        return shown(view! { <crate::screens::certificate_one::Preview state=state /> });
    }
    // address: #certall-{full,event,one,nomatch,empty,created,create,createno,createmissing,createteam,createteammissing,createmember,createpreview,createdesign,createfailed,creating,readonly,loading,error,offline}[-ar|-fr][-day][-phone] | P4.10 Certificates, and Create | Figma's six (122:19796, 122:20174, 122:20337, 122:31763, 122:31822) | lang day phone
    if let Some(state) = asked.state("#certall-", "full") {
        return shown(view! { <crate::screens::certificates_all::Preview state=state /> });
    }
    // address: #certs-{designs,first,long,readonly,loading,error,offline}[-ar|-fr][-day][-phone] | P4.10 Certificates, designs | Figma's list (124:22427) | lang day phone
    if let Some(state) = asked.state("#certs-", "designs") {
        return shown(view! {
            <crate::screens::certificate_designs::CertificateDesignsPreview state=state />
        });
    }
    // address: #contacts-{full,organisations,writer,none,empty,loading,error,offline,blocked,group,club,options,groups,edit,noname,taken,failed,deleted}[-ar|-fr][-day][-phone] | P7.04 Contacts | Figma's people and organisations (291:37190) | lang day phone
    // address: #contact-{full,options,company,long,readonly,shared,sharedtitle,find,sharetitle,notshared,note,notenotsaved,delete,notdeleted,deletefiles,filenotopened,gone,loading,error,offline,new,filled,addpart,company2,parts,file,filerefused,noname,wrongemail,incomplete,sharewith,groupwritten,groupadded,saving,notsaved,formoffline,saved,edit}[-ar|-fr][-day][-phone] | P7.05 A contact, P7.06 Add an entry | Samir Haddad and Brandt Algérie as Figma draws them (291:37191, 291:41491); from "new" on, the form | lang day phone
    if let Some(state) = asked.state("#contact-", "full") {
        return shown(view! { <crate::screens::contacts::ContactsPreview state=state one=true /> });
    }
    if let Some(state) = asked.state("#contacts-", "full") {
        return shown(view! { <crate::screens::contacts::ContactsPreview state=state /> });
    }
    // address: #timetables-{full,sheet,typing,badrow,options,readonly,readonlysheet,offline,empty,nogroups,loading,error,blocked,notsaved,deleted,weekdeleted,notdeleted,session,nosubject,sessionend,sessionnotsaved,change,copy,year,yearoptions,nodates,perioddeleted,period,noname,changeperiod,oddeven,group,level,leveloptions,nolevelgroups,groups,groupsfirst,groupsremove,groupsnotsaved,groupname,grouptaken,editors,editorslevel,limited}[-ar|-fr][-day][-phone] | P7.09 Timetables and year calendar | Figma's group and year (293:40327); on a phone the first ones are the list | lang day phone
    if let Some(state) = asked.state("#timetables-", "full") {
        return shown(view! { <crate::screens::timetables::TimetablesPreview state=state /> });
    }
    // address: #inbox-{full,kinds,note,message,warning,empty,loading,error,offline,olderloading,olderfailed,visitor}[-ar|-fr][-day][-phone] | P2.14 Inbox | Figma's five notes (80:1171); "kinds" has every kind the app writes; "note", "message" and "warning" open one on a phone | lang day phone
    if let Some(state) = asked.state("#inbox-", "full") {
        return shown(view! { <crate::screens::inbox::InboxPreview state=state /> });
    }
    // address: #free-{full,unknown,nobody,exams,empty,asking,loading,error,person,personnone,personsearch,personloading,personexams,persononly,find,findnone,findempty,findadd,findpick,findunknown,findexams,week,weekunknown,hour,hourunknown}[-ar|-fr][-day][-phone] | P7.11 Who's free | Figma's Tuesday 15 December (294:41823) | lang day phone
    if let Some(state) = asked.state("#free-", "full") {
        return shown(view! { <crate::screens::free::FreePreview state=state /> });
    }
    // address: #papers-{full,kept,options,readonly,limited,empty,nothingkept,noneread,loading,error,offline,blocked,paper,gone,keptpaper,accepted,refused,more,update,answerscan,notupdated,remind,delete,notdeleted,scan,pdf,nopdf,add,parts,uploading,stopped,toobig,notitle,notsaved,formoffline,edit,camera,nocamera,missingcamera}[-ar|-fr][-day][-phone] | P7.07 Secretary, P7.08 A paper | Figma's papers (292:41338, 292:41339); from "paper" on, one is open, and from "add" on its form; the cameras are only on a phone | lang day phone
    if let Some(state) = asked.state("#papers-", "full") {
        return shown(view! { <crate::screens::papers::PapersPreview state=state /> });
    }
    // address: #pq-{full,loading,empty,moving,delete,error,unloaded,admins,preview}[-ar|-fr][-day][-phone] | P0.40 Profile questions | Figma's questions (35:4970) | lang day phone
    if let Some(state) = asked.state("#pq-", "full") {
        return shown(
            view! { <crate::screens::profile_questions::ProfileQuestionsPreview state=state /> },
        );
    }
    // address: #qe-{full,new,error,saving,saved,failed,field,hidden,choice,fewchoices}[-ar|-fr][-day][-phone] | P0.41 Question editor | Figma's question (35:5193) | lang day phone
    if let Some(state) = asked.state("#qe-", "full") {
        return shown(
            view! { <crate::screens::question_editor::QuestionEditorPreview state=state /> },
        );
    }
    // address: #boards-{full,empty,loading,error}[-ar|-fr][-day][-phone] | P0.38 Past boards | Figma's two boards (34:4920) | lang day phone
    if let Some(state) = asked.state("#boards-", "full") {
        return shown(view! { <crate::screens::past_boards::PastBoardsPreview state=state /> });
    }
    // address: #pp-{full,board,little,about,badges,admin,loading,notfound,error,long}[-ar|-fr][-day][-phone] | P0.45 Public profile | Figma's Amina Belkacem (243:113852) | lang day phone
    if let Some(state) = asked.state("#pp-", "full") {
        return shown(
            view! { <crate::screens::public_profile::PublicProfilePreview state=state /> },
        );
    }
    // address: #notify-{full,notitle,sending,sent,notsent,received}[-ar|-fr][-day][-phone] | P0.46 Send a notification | Figma's twelve who missed three sessions (243:114666) | lang day phone
    if let Some(state) = asked.state("#notify-", "full") {
        return shown(view! { <crate::screens::notify::NotifyPreview state=state /> });
    }
    // address: #past-{full,add,edit,saved,empty,notsaved,loading}[-ar|-fr][-day][-phone] | P0.47 Past years | Figma's 2022–2023 board (330:142603) | lang day phone
    if let Some(state) = asked.state("#past-", "full") {
        return shown(view! { <crate::screens::past_years::PastYearsPreview state=state /> });
    }
    // address: #handover-{full,choose,all,confirm,set,done,left,notsaved}[-ar|-fr][-day][-phone] | P0.48 Handover | Figma's Handover 2027 (408:177283 to 408:177774) | lang day phone
    if let Some(state) = asked.state("#handover-", "full") {
        return shown(view! { <crate::screens::handover::HandoverPreview state=state /> });
    }
    // address: #close-{full,closing,closed,error}[-ar|-fr][-day][-phone] | P0.31b Close the account | Figma's Rayan Boudiaf (415:93345) | lang day phone
    if let Some(state) = asked.state("#close-", "full") {
        return shown(view! { <crate::screens::close_account::CloseAccountPreview state=state /> });
    }
    // address: #unlock-{full,unlocking,error,done}[-ar|-fr][-day][-phone] | P0.42 Unlock an answer | Figma's Amina Belkacem (35:5410) | lang day phone
    if let Some(state) = asked.state("#unlock-", "full") {
        return shown(view! { <crate::screens::unlock::UnlockPreview state=state /> });
    }
    // address: #aud-{full,nobody,unfinished,error,picked}[-ar|-fr][-day][-phone] | P0.43 Audience rule editor | Figma's Embedded Systems (35:5524) | lang day phone
    if let Some(state) = asked.state("#aud-", "full") {
        return shown(view! { <crate::screens::audience::AudiencePreview state=state /> });
    }
    // address: #suspend-{full,ban,suspending,error,done}[-ar|-fr][-day][-phone] | P0.36 Suspend or ban | Figma's Amina Belkacem (34:4627) | lang day phone
    if let Some(state) = asked.state("#suspend-", "full") {
        return shown(view! { <crate::screens::suspend::SuspendPreview state=state /> });
    }
    // address: #ul-{full,both,nosize,saved,none,loading,error,failed}[-ar|-fr][-day][-phone] | P5.14 Upload limits | 38.4 of 100 GB used (381:33745) | lang day phone
    if let Some(state) = asked.state("#ul-", "full") {
        return shown(view! { <crate::screens::upload_limits::UploadLimitsPreview state=state /> });
    }
    // address: #np-{full,find,reason,added,change,error,empty,loading}[-ar|-fr][-day][-phone] | P5.11 Don't want to appear in posts | Figma's four people (175:101613) | lang day phone
    if let Some(state) = asked.state("#np-", "full") {
        return shown(view! { <crate::screens::no_posts::NoPostsPreview state=state /> });
    }
    // address: #picture-{full,member,unknown,loading,gone,saved,savedpeople,unsaved,offline,hidden,person,video,playing,lost,bad,tagadded,tagfound,tagguest,tagnobody,tagpeople,tagshort,tagtype,tagwaits}[-ar|-fr][-day][-phone] | P5.04 Picture | Figma's picture, the 18th of 61 (163:3703) | lang day phone
    if let Some(state) = asked.state("#picture-", "full") {
        return shown(view! { <crate::screens::picture::PicturePreview state=state /> });
    }
    // address: #my-pictures-{full,videos,loading,error,none}[-ar|-fr][-day][-phone] | P8.10 Your pictures and videos | Figma's three albums (375:60514, 375:60698) | lang day phone
    if let Some(state) = asked.state("#my-pictures-", "full") {
        return shown(view! { <crate::screens::my_pictures::MyPicturesPreview state=state /> });
    }
    // address: #tasks-{full,opened,due,withoutclub,parts,empty,loading,error,listoffline,listlong,none,took,richtext,conversation,replyadd,replychosen,replyalbum,writing,sending,notsent,offline,notdone,status,more,addpeople,people,delete,oneloading,gone,oneerror,long,private,note,letter,done,formnew,formtext,formself,formwho,formaddpart,formparts,formdue,formnotitle,formtoobig,formsending,formnotsent,formoffline,formedit,club,clubteam,clubempty,clubdone,clubloading,cluberror,noton,offered,joined}[-ar|-fr][-day][-phone] | P7.01, P7.02, P7.03, P7.12 Tasks and tickets | Figma's tickets on Tue 8 Dec (278:31188, 279:31972, 288:33978, 289:35349) | lang day phone
    if let Some(state) = asked.state("#tasks-", "full") {
        return shown(view! { <tickets::TasksPreview state=state /> });
    }
    // address: #meetings-{full,history,nomatch,none,loading,error,listoffline,export,open,coming,guest,files,long,more,cancel,add,addtext,addfile,addbig,notadded,ask,asknot,question,questionopen,questionread,report,reportsaving,reportnotsaved,reportempty,came,saved,read,see,closed,closedguest,oneloading,gone,oneerror,offline,notdone,formnew,formfilled,formempty,formnoplace,formnotsent,formsending,formpeople,formfound,formedit,formoffline}[-ar|-fr][-day][-phone] | P7.14 Meetings | Figma's Board meeting (407:50271), on Wed 16 Dec | lang day phone
    if let Some(state) = asked.state("#meetings-", "full") {
        return shown(view! { <meetings::MeetingsPreview state=state /> });
    }
    // address: #club-{full,visitor}[-ar|-fr][-day][-phone] | P6.01 Club | The tab's list (186:34158) | lang day phone
    if let Some(state) = asked.state("#club-", "full") {
        let of = crate::screens::club::ClubPage::List;
        return shown(view! { <club::ClubPreview state=state of=of /> });
    }
    // address: #achievements-{list,power,loading,empty,error,offline,long,present,presentnext}[-ar|-fr][-day][-phone] | P6.03 Achievements | Figma's six results (187:31276) | lang day phone
    if let Some(state) = asked.state("#achievements-", "list") {
        let of = crate::screens::club::ClubPage::Achievements;
        return shown(view! { <club::ClubPreview state=state of=of /> });
    }
    // address: #achievement-{one,mine,about,artwork,draft,waits,gone,oneerror,nofiles,onlycover,covervideo,moment,asked,oneoffline,whole}[-ar|-fr][-day][-phone] | P6.04 One achievement | Roboko 2026 (187:31701) | lang day phone
    if let Some(state) = asked.state("#achievement-", "one") {
        let of = crate::screens::club::ClubPage::Achievements;
        return shown(view! { <club::ClubPreview state=state of=of /> });
    }
    // address: #achievementform-{form,formnew,formnoname,formartwork,formposter,formkind,formbig,formgoing,formstopped,formsaving,formpublished,formnotpublished,formdelete,formmedia,formasked,formchoose,formnochoice,formask,formparts,formfact,formpicture,formperson,formfind,formoffline}[-ar|-fr][-day][-phone] | P6.05 The achievement's editor | Roboko 2026 (188:31958) | lang day phone
    if let Some(state) = asked.state("#achievementform-", "form") {
        let of = crate::screens::club::ClubPage::Achievements;
        return shown(view! { <club::ClubPreview state=state of=of /> });
    }
    // address: #memberworks-{list,power,empty,loading,error,offline,long,arrange,arrangeempty,arrangefailed,arrangeoffline,one,onemine,onehidden,oneteam,onelittle,onewaits,onegone,oneerror,oneoffline,form,formnew,formnoname,formsaving,formnotsaved,formdelete,formteam,formpictures,formfiles,formparts,formoffline}[-ar|-fr][-day][-phone] | P6.20, P6.21 Our members' projects | Figma's four (240:77016, 240:77796) | lang day phone
    if let Some(state) = asked.state("#memberworks-", "list") {
        let of = crate::screens::club::ClubPage::MemberWorks;
        return shown(view! { <club::ClubPreview state=state of=of /> });
    }
    // address: #members-{teams,atoz,skill,name,team,nomatch,loading,offline,error,notyours,personwaits,persongone}[-ar|-fr][-day][-phone] | P6.22 Members | Figma's teams (404:61673) | lang day phone
    if let Some(state) = asked.state("#members-", "teams") {
        return shown(view! { <members::MembersPreview state=state /> });
    }
    // address: #calendar-{full,mine,nomine,exams,empty,loading,offline,error,long,session,task,holiday,meetingwaits,meetingerror}[-ar|-fr][-day][-phone] | P6.24 Club calendar | Figma's week (411:98421), on Sun 14 Dec 2025 | lang day phone
    if let Some(state) = asked.state("#calendar-", "full") {
        return shown(view! { <calendar::CalendarPreview state=state /> });
    }
    // address: #news-{full,open,power,powermembers,older,empty,loading,error,offline,long,write,writenew,writenotitle,writesending,writepicture,writesaving,writeoffline,edit,editnotsaved,posted,postedmembers,notposted,deleted}[-ar|-fr][-day][-phone] | P6.23 News | Figma's posts (406:129225), on Mon 8 Dec | lang day phone
    if let Some(state) = asked.state("#news-", "full") {
        return shown(view! { <news::NewsPreview state=state /> });
    }
    // address: #about-{full,visitor,edits,loading,error,offline,long,down,flash,editabout}[-ar|-fr][-day][-phone] | P6.02 About Wameedh | The board of 2026 to 2027 (186:35534) | lang day phone
    if let Some(state) = asked.state("#about-", "full") {
        let of = crate::screens::club::ClubPage::About;
        return shown(view! { <club::ClubPreview state=state of=of /> });
    }
    // address: #guide-{full,what,why,when,videos,novideo,edits,loading,error,offline,edit,addvideo,notvideo,notsaved,offlineedit}[-ar|-fr][-day][-phone] | P6.17 First-year guide | Its four parts (239:77907) | lang day phone
    if let Some(state) = asked.state("#guide-", "full") {
        let of = crate::screens::club::ClubPage::Guide(None);
        return shown(view! { <club::ClubPreview state=state of=of /> });
    }
    // address: #projects-{full,notjoined,visitor,none,loading,error,offline,long,head,hidden,menu,notdone,mentor,mentorfound,delete,form,formnew,formnoname,formsaving,formnotsaved,formwho,formmentor,formoffline}[-ar|-fr][-day][-phone] | P6.06 Projects | Figma's three projects (235:81038, 235:82547), on Tue 8 Dec | lang day phone
    if let Some(state) = asked.state("#projects-", "full") {
        let of = crate::screens::projects::Beside::List;
        return shown(view! { <projects::ProjectsPreview state=state of=of /> });
    }
    // address: #project-{full,noteam,ask,asknew,sending,notsent,asked,notwithdrawn,refused,refusednoword,noneleft,elsewhere,notopen,accepted,visitor,login,washidden,gone,loading,error,offline,long}[-ar|-fr][-day][-phone] | P6.07 A project | Figma's Smart greenhouse (237:79886, 237:80768) | lang day phone
    if let Some(state) = asked.state("#project-", "full") {
        let of = crate::screens::projects::Beside::Project("p2".into());
        return shown(view! { <projects::ProjectsPreview state=state of=of /> });
    }
    // address: #projectspace-{tasks,team,about,mentor,mentorteam,mentorabout,none,mentornone,loading,error,offline,long,leave,leaving,notleft,notin,add,addfound,notadded,mate,takeoff,task,taskreopened,taskhanded,taskvalidated,taskask,check,checking,notchecked,checkreopened,checkdone,checkopen,new,edit,editdelete}[-ar|-fr][-day][-phone] | P6.19 Project space | Figma's Smart greenhouse (238:77513) | lang day phone
    if let Some(state) = asked.state("#projectspace-", "tasks") {
        let of = crate::screens::projects::Beside::Space("p2".into());
        return shown(view! { <projects::ProjectsPreview state=state of=of /> });
    }
    // address: #projectrequests-{full,mentor,message,messagesending,messagenotsent,accepting,taken,noneleft,decided,empty,loading,error,offline}[-ar|-fr][-day][-phone] | P6.08 Applications to join | Figma's three requests (237:81764, 237:82083) | lang day phone
    if let Some(state) = asked.state("#projectrequests-", "full") {
        let of = crate::screens::projects::Beside::Requests;
        return shown(view! { <projects::ProjectsPreview state=state of=of /> });
    }
    // address: #learn-{full,mentorspace,runs,reopened,allin,overdue,nosessions,loading,error,offline,long,session,sessionempty,sessionloading,sessionerror,sessionoffline,task,taskfiles,tasksending,taskstopped,tasktoobig,taskask,taskhanding,tasknotsent,taskadd,tasklink,tasklinkbad,taskhanded,tasklate,taskdone,taskclosed,taskoverdue,taskreopened,taskoffline,taskloading,taskerror,taskteam,taskteamfiles,taskteamhanded,team,teamnojob,teamloading,teamerror,teamoffline,mentor,mentorgroup,mentornone,mentornojob,mentorsigning,mentorsigned,mentornotsigned,mentorloading,mentorerror,mentoroffline,mentorhands,checkone,checkdone,person,personsigned,personsigning,personnotsigned,personloading,personerror,personoffline,job,jobsaving,jobnotsaved,jobnotitle}[-ar|-fr][-day][-phone] | P3.01, P3.02, P3.03, P3.06, P3.07 Learning space | Figma's Embedded Systems (94:2063, 94:2643, 99:2356, 99:2178) | lang day phone
    if let Some(state) = asked.state("#learn-", "full") {
        return shown(view! { <learning::LearnPreview state=state /> });
    }
    // address: #wtasks-{full,empty,loading,error,offline,menu,order,notordered,edit,new,newteams,groups,nogroups,people,addpeople,closed,notitle,notsaved,saving,delete,editloading,editerror,editoffline}[-ar|-fr][-day][-phone] | P3.04 Tasks and a task's editor | Figma's five tasks (96:2025) | lang day phone
    if let Some(state) = asked.state("#wtasks-", "full") {
        return shown(view! { <learning::WorkshopTasksPreview state=state /> });
    }
    // address: #hands-{full,done,missing,teams,empty,checked,loading,error,closed,menu,menuclosed,close,select,one,late,comment,saving,notdone,onedone,notin,notopened,offline,reopen,reopenall,reopensome,reopennotsaved}[-ar|-fr][-day][-phone] | P3.05 Hand-ins | Figma's Task 3 (92:968) | lang day phone
    if let Some(state) = asked.state("#hands-", "full") {
        return shown(view! { <learning::HandsPreview state=state /> });
    }
    // address: #ticketrules-{full,one,changed,saving,saved,notsaved,loading,error,readonly}[-ar|-fr][-day][-phone] | P7.13 Who can open tickets to whom | Figma's ticks (290:35566) | lang day phone
    if let Some(state) = asked.state("#ticketrules-", "full") {
        return shown(view! { <tickets::RulesPreview state=state /> });
    }
    // address: #schedule-{full,week,none,offline,notsaved,loading,error,exams,holiday,notyet,nogroup,removed,time,class,add,times,sheetnotsaved,menu,subject,subjectnone,subjectloading,subjecterror,subjectnotsaved,changed,notchanged,taken,mixed}[-ar|-fr][-day][-phone] | P7.10 My schedule | Figma's week (294:42208), now 13:20 on Tue 15 Dec | lang day phone
    if let Some(state) = asked.state("#schedule-", "full") {
        return shown(view! { <crate::screens::schedule::SchedulePreview state=state /> });
    }
    // address: #names-{full,empty,confirmed,error,loading}[-ar|-fr][-day][-phone] | P5.09 Names guests typed | Figma's list | lang day phone
    if let Some(state) = asked.state("#names-", "full") {
        return shown(view! { <crate::screens::guest_names::GuestNamesPreview state=state /> });
    }
    // address: #review-{full,grid,gridfilter,filter,select,rated,hidden,comment,done,none,loading,error,unsaved,offline,video}[-ar|-fr][-day][-phone] | P5.03 Review | Figma's 61 pictures, 43 not rated (162:3428) | lang day phone
    if let Some(state) = asked.state("#review-", "full") {
        return shown(view! { <crate::screens::review::ReviewPreview state=state /> });
    }
    // address: #upload-{where,noalbum,other,typing,over,check,big,wrong,going,video,failed,drive,offline,done,member,loading,error,people,peoplechosen}[-ar|-fr][-day][-phone] | P5.02 Upload pictures | Figma's 12 pictures (160:1138) and 7 files (161:1353) | lang day phone
    if let Some(state) = asked.state("#upload-", "where") {
        return shown(view! { <crate::screens::upload_media::UploadPreview state=state /> });
    }
    // address: #media-{full,menu,loading,empty,error,offline,long,searchworkshop,searchperson,searchdate,searchall,searchany,searchnone,searchnothing,searchloading,searcherror,export,exportpictures,exportzip,exportready,exporterror,exportlist,all,alldeleted,allerror,allfilter,allfiltered,allkept,allloading,allnone,allpick,allrating,hidden,hiddennone,hiddenpicked}[-ar|-fr][-day][-phone] | P5.01 Media | Figma's five albums (157:425) | lang day phone
    // address: #album-{full,member,loading,session,error,offline,filter,filtered,filternone,filterrating}[-ar|-fr][-day][-phone] | P5.01 an album | Figma's Embedded Systems (157:313) | lang day phone
    // address: #folders-{full,empty,loading,error,offline,new,taken}[-ar|-fr][-day][-phone] | P5.15 Folders | Figma's four folders (906:59899, 947:59546) | lang day phone
    // address: #folder-{full,empty,loading,error,offline,menu,menuempty,edit,deleted}[-ar|-fr][-day][-phone] | P5.15 inside a folder | Figma's Visits to companies (906:60107, 947:60097) | lang day phone
    for (name, inside) in [("#folders-", false), ("#folder-", true)] {
        if let Some(state) = asked.state(name, "full") {
            return shown(
                view! { <crate::screens::media::MediaPreview state=state album=false folders=Some(inside) /> },
            );
        }
    }
    for (name, album) in [("#media-", false), ("#album-", true)] {
        if let Some(state) = asked.state(name, "full") {
            return shown(
                view! { <crate::screens::media::MediaPreview state=state album=album /> },
            );
        }
    }
    // address: #grant-{full,add,take,error}[-ar|-fr][-day][-phone] | P0.35 Right to grant powers | Figma's abdallah and Mahdi Haddad (34:4502) | lang day phone
    if let Some(state) = asked.state("#grant-", "full") {
        return shown(view! { <crate::screens::grant_right::GrantRightPreview state=state /> });
    }
    // address: #lg-{notlinked,waiting,linked,unlink,used,cancelled,failed,loading,error,offline,notunlinked}[-ar|-fr][-day][-phone] | P2.20 Link GitHub | Figma's rayan-b (416:59649), without the repositories (phase 6) | lang day phone
    if let Some(state) = asked.state("#lg-", "notlinked") {
        return Some(account::link_github(state));
    }
    // address: #fonts-{full,pick,uploading,wrong,uploaded,applying,applied,all,reset,upload,uploadnone}[-ar|-fr][-day][-phone] | P0.44 Fonts | Noto Sans and Rubik uploaded (73:14296) | lang day phone
    if let Some(state) = asked.state("#fonts-", "full") {
        return shown(view! { <crate::screens::fonts::FontsPreview state=state /> });
    }
    // address: #titles-{full,many,manynew,new,noname,saving,saved,failed,delete}[-ar|-fr][-day][-phone] | P0.34 Titles | Figma's six titles, Media team open (34:4293) | lang day phone
    if let Some(state) = asked.state("#titles-", "full") {
        return shown(view! { <crate::screens::titles::TitlesPreview state=state /> });
    }
    // address: #powers-{full,loading,error}[-ar|-fr][-day][-phone] | P0.33 Powers list | Figma's rows (33:4557) | lang day phone
    if let Some(state) = asked.state("#powers-", "full") {
        return shown(view! { <crate::screens::powers_list::PowersListPreview state=state /> });
    }
    // address: #give-{person,titles,powers,where,whereone,reviewone,review,giving,error,done}[-ar|-fr][-day][-phone] | P0.32 Give a title | Figma's Amina Belkacem and Media team (134:19832 to 134:21745) | lang day phone
    if let Some(state) = asked.state("#give-", "full") {
        return shown(view! { <crate::screens::give_title::GiveTitlePreview state=state /> });
    }
    // address: #manage-{full,loading,nothing,offline,error}[-ar|-fr][-day][-phone] | P1.10 Manage (phone) | the app admin's eleven tools (57:3214) | lang day phone
    if let Some(state) = asked.state("#manage-", "full") {
        return shown(view! { <crate::screens::manage::ManagePreview state=state /> });
    }
    // address: #wm-{full,empty,loading,error,deleted,deletefailed,archive,archived,archiveempty,archivefailed,tickets,options,optionsdraft,optionsarchive,hidden}[-ar|-fr][-day][-phone] | P1.22 Workshop management | Figma's two drafts (453:43182) | lang day phone
    if let Some(state) = asked.state("#wm-", "full") {
        return shown(
            view! { <crate::screens::workshop_management::WorkshopManagementPreview screen="wm" state=state /> },
        );
    }
    // address: #nw-{full,creating,noname,taken,error}[-ar|-fr][-day][-phone] | P1.11 New workshop | Figma's names (57:3323) | lang day phone
    if let Some(state) = asked.state("#nw-", "full") {
        return shown(
            view! { <crate::screens::workshop_management::WorkshopManagementPreview screen="nw" state=state /> },
        );
    }
    // address: #we-{full,loading,error,allfilled,more,tickets,ticketpick,ticketsent,ticketall,ticketfailed,notsaved,posteddelete,postedmore,overmore,ticketadded,ticketelse,ticketnobody}[-ar|-fr][-day][-phone] | P1.12 Workshop editor | Figma's Embedded Systems (57:3436) | lang day phone
    if let Some(state) = asked.state("#we-", "full") {
        return shown(
            view! { <crate::screens::workshop_editor::WorkshopEditorPreview screen="we" state=state /> },
        );
    }
    // address: #wb-{full,saving,saved,notsaved,toolong,noname,offline}[-ar|-fr][-day][-phone] | P1.13 Basics | Figma's Embedded Systems (453:4939) | lang day phone
    if let Some(state) = asked.state("#wb-", "full") {
        return shown(
            view! { <crate::screens::workshop_editor::WorkshopEditorPreview screen="wb" state=state /> },
        );
    }
    // address: #wk-{full,empty,uploading,changing,stopped,big,wrong,refused,removed,notremoved,offline,readonly}[-ar|-fr][-day][-phone] | P1.13 Artwork | A stand-in picture on Embedded Systems (931:98278) | lang day phone
    if let Some(state) = asked.state("#wk-", "full") {
        return shown(
            view! { <crate::screens::workshop_editor::WorkshopEditorPreview screen="wk" state=state /> },
        );
    }
    // address: #wa-{full,nobody,saving,notsaved,and}[-ar|-fr][-day][-phone] | P1.14 Audience | Figma's Embedded Systems (453:198) | lang day phone
    if let Some(state) = asked.state("#wa-", "full") {
        return shown(
            view! { <crate::screens::workshop_editor::WorkshopEditorPreview screen="wa" state=state /> },
        );
    }
    // address: #ws-{full,empty,delete,saving,notsaved,group,groupdelete,groupdeletelast,groupown,groups,groupsession}[-ar|-fr][-day][-phone] | P1.15 Sessions and rooms | Figma's Embedded Systems (453:10131) | lang day phone
    if let Some(state) = asked.state("#ws-", "full") {
        return shown(
            view! { <crate::screens::workshop_editor::WorkshopEditorPreview screen="ws" state=state /> },
        );
    }
    // address: #rt-{lists,gif,addpicture,media,medianone,medialoading,mediaerror,addtable,table,link,notread,read,readall}[-ar|-fr][-day][-phone] | Formatted text | the board meeting's programme (406:34859); read: a session's text (1238:65035) | lang day phone
    if let Some(state) = asked.state("#rt-", "lists") {
        return shown(view! { <rich_text::RichTextPreview state=state /> });
    }
    // address: #wse-{full,text,bold,link,sending,notsent,toobig,taken,endbefore,saving,room}[-ar|-fr][-day][-phone] | P1.15 Session editor | Figma's Embedded Systems (453:10378) | lang day phone
    if let Some(state) = asked.state("#wse-", "full") {
        return shown(
            view! { <crate::screens::workshop_editor::WorkshopEditorPreview screen="wse" state=state /> },
        );
    }
    // address: #wdt-{full,endbefore,date,months,years}[-ar|-fr][-day][-phone] | P1.16 Date and time | Figma's Embedded Systems (453:20620) | lang day phone
    if let Some(state) = asked.state("#wdt-", "full") {
        return shown(
            view! { <crate::screens::workshop_editor::WorkshopEditorPreview screen="wdt" state=state /> },
        );
    }
    // address: #wsc-{full,noseats,more,saving,notsaved,date,hours}[-ar|-fr][-day][-phone] | P1.18 Seats and closing | Figma's Embedded Systems (453:27772) | lang day phone
    if let Some(state) = asked.state("#wsc-", "full") {
        return shown(
            view! { <crate::screens::workshop_editor::WorkshopEditorPreview screen="wsc" state=state /> },
        );
    }
    // address: #wf-{full,none,delete,notsaved,menu,languages,preview,previewpic,previewall,qchoice,qfile,qgrid,qnoquestion,qnotsaved,qnotypes,qparagraph,qpicture,qpicturenone,qpictureuploading,qpicturestopped,qpicturebig,qpicturewrong,qpicturemissing,qsaved,qscale}[-ar|-fr][-day][-phone] | P1.19 Application form | Figma's Embedded Systems (59:3762) | lang day phone
    if let Some(state) = asked.state("#wf-", "full") {
        return shown(
            view! { <crate::screens::workshop_editor::WorkshopEditorPreview screen="wf" state=state /> },
        );
    }
    // address: #wfd-{full,off,none,chosen,nomatch,loading,error,notsaved,readonly,offline,questions,menu,preview}[-ar|-fr][-day][-phone] | P4.11 Feedback before the certificate | Figma's Embedded Systems (640:99074, 640:99302, 640:99582, 642:983, 654:4048) | lang day phone
    if let Some(state) = asked.state("#wfd-", "full") {
        return shown(
            view! { <crate::screens::workshop_editor::WorkshopEditorPreview screen="wfd" state=state /> },
        );
    }
    // address: #fdan-{full,second,one,person,onep,nomatch,empty,loading,error,offline}[-ar|-fr][-day][-phone] | P4.12 Feedback answers | Figma's four workshops (647:99824, 647:100002, 647:100169, 654:4224) | lang day phone
    if let Some(state) = asked.state("#fdan-", "full") {
        return shown(view! { <crate::screens::feedback_answers::Preview state=state /> });
    }
    // address: #wp-{missing,publishing,failed,published}[-ar|-fr][-day][-phone] | P1.23 Publish | Figma's Embedded Systems, artwork and content missing (59:4298) | lang day phone
    if let Some(state) = asked.state("#wp-", "full") {
        return shown(
            view! { <crate::screens::workshop_editor::WorkshopEditorPreview screen="wp" state=state /> },
        );
    }
    // address: #wh-{full,visitor,nothing,loading,offline,error,long,several,month,all,allerror,allloading,alllong,allnone,alloffline,allpast,monthloading}[-ar|-fr][-day][-phone] | P1.01 Workshops | Figma's week of 6 Dec (73:27439, 73:26936) | lang day phone
    if let Some(state) = asked.state("#wh-", "full") {
        return shown(
            view! { <crate::screens::workshops_home::WorkshopsHomePreview state=state /> },
        );
    }
    // address: #search-{full,recent,none,searching,offline,error}[-ar|-fr][-day][-phone] | P1.02 Search | Figma's stm32 (53:1995, 453:93698) | lang day phone
    if let Some(state) = asked.state("#search-", "full") {
        return shown(view! { <crate::screens::search::SearchPreview state=state /> });
    }
    // address: #wpg-{full,nopicture,trace,members,chosen,igee,level,set,closed,past,pastpictures,long,applied,waitlist,seatsfull,accepted,offline,loading,error,gone}[-ar|-fr][-day][-phone] | P1.03 Workshop page | Figma's Embedded Systems (55:1796, 55:3008) | lang day phone
    if let Some(state) = asked.state("#wpg-", "full") {
        return shown(view! { <crate::screens::workshop_page::WorkshopPagePreview state=state /> });
    }
    // address: #ap-{full,error,uploading,sending,notsent,offline,closed,sent,waiting,loading,loaderror,onetap}[-ar|-fr][-day][-phone] | P1.04 Apply | Figma's Embedded Systems form (56:2224, 140:8864); onetap has no questions | lang day phone
    if let Some(state) = asked.state("#ap-", "full") {
        return shown(
            view! { <crate::screens::workshop_page::WorkshopPagePreview state=state apply=true /> },
        );
    }
    // address: #st-{full,reviewed,accepted,group,waiting,freed,declined,withdrawing,withdrawingfailed,withdrawn,loading,error,offline}[-ar|-fr][-day][-phone] | P1.05 Application status | Figma's Embedded Systems (56:2500, 453:33172) | lang day phone
    if let Some(state) = asked.state("#st-", "full") {
        return shown(
            view! { <crate::screens::workshop_page::WorkshopPagePreview state=format!("status:{state}") apply=true /> },
        );
    }
    // address: #tickets-{full,empty,loading,offline,error}[-ar|-fr][-day][-phone] | P1.06 My tickets | Figma's tickets on 7 Dec (56:2656, 453:71242) | lang day phone
    // address: #ticket-{full,group,open,offline,checked,loading}[-ar|-fr][-day][-phone] | P1.07 Ticket | Figma's Embedded Systems (377:103089, 453:80554) | lang day phone
    for (name, one) in [("#tickets-", false), ("#ticket-", true)] {
        if let Some(state) = asked.state(name, "full") {
            return shown(
                view! { <crate::screens::tickets::TicketsPreview one=one state=state /> },
            );
        }
    }
    // address: #up-all[-ar|-fr][-day][-phone] | P1.24 Upload states | Figma's five rows (453:47038) | lang day phone
    if asked.state("#up-", "").is_some() {
        return shown(view! { <crate::screens::apply_form::UploadStatesPreview /> });
    }
    // address: #person-{full,titles,powers,came,camefix,camenotsaved,camenone,cameloading,cameerror,loading,error,long,log,note,posts,postson,postserror,postslog,fill,fillfile,fillnofile,givestar,stargiven,takeback,points,notify,sent}[-ar|-fr][-day][-phone] | P0.31 Person | Figma's Amina Belkacem (73:13663) | lang day phone
    if let Some(state) = asked.state("#person-", "full") {
        return shown(view! { <crate::screens::person::PersonPreview state=state /> });
    }
    // address: #inactive-{full,picked,remove,keeps,removing,removed,notremoved,empty,loading,error,offline,long,again,give,given,againempty}[-ar|-fr][-day][-phone] | P8.02, P8.03 Inactive members | Figma's six inactive members and the two who came back (300:31187, 300:35622) | lang day phone
    if let Some(state) = asked.state("#inactive-", "full") {
        return shown(view! { <inactive::InactivePreview state=state /> });
    }
    // address: #badges-{full,reads,new,edit,two,hand,toobig,sending,noname,saving,notsaved,give,holders,waiting,picked,confirmed,none,rules,every,points,added,addrule,decide,due,stargiven,duenone,loading,error,offline}[-ar|-fr][-day][-phone] | P8.01 Badges and stars | Figma's badges and their rules (316:52445), without On a team and Builder, which come with phase 6 | lang day phone
    if let Some(state) = asked.state("#badges-", "full") {
        return shown(view! { <badges::BadgesPreview state=state /> });
    }
    // address: #my-badges-{full,one,plain,some,ahead,empty,loading,error,offline}[-ar|-fr][-day][-phone] | P8.01 Your badges and stars | Figma's five badges and two stars (316:52038) | lang day phone
    if let Some(state) = asked.state("#my-badges-", "full") {
        return shown(view! { <badges::MyBadgesPreview state=state /> });
    }
    // address: #recapedit-{full,text,number,unread,sending,addscreen,added,addlayer,person,sheet,removed,choose,personadd,personadded,emptytext,saving,saved,notsaved,without,reset,play,loading,error}[-ar|-fr][-day][-phone] | P8.09, P8.11 The recap editor | Figma's First years 2026 and Amina's (377:58594, 330:48866) | lang day phone
    if let Some(state) = asked.state("#recapedit-", "full") {
        return shown(view! { <recap::RecapEditorPreview state=state /> });
    }
    // address: #recapadmin-{full,days,nothing,preparing,ready,sent,notsent,reads,templates,add,addnone,remove,notsaved,loading,error}[-ar|-fr][-day][-phone] | P8.06, P8.11 Making the year recaps | Figma's four templates (302:33222, 376:65655) | lang day phone
    if let Some(state) = asked.state("#recapadmin-", "full") {
        return shown(view! { <recap::RecapAdminPreview state=state /> });
    }
    // address: #recap-{opening,year,numbers,stars,pictures,picture,took,light,thanks,saved,notsaved,loading,waiting,later,none,lost,error,nomedia,noposts,long}[-ar|-fr][-day][-phone] | P8.05 Your year recap | Figma's Amina Belkacem, 2026 to 2027 (305:44961), without the two competitions, which come with phase 6 | lang day phone
    if let Some(state) = asked.state("#recap-", "year") {
        return shown(view! { <recap::RecapPreview state=state /> });
    }
    // address: #people-{full,empty,nopower,loading,error,offline,long,same}[-ar|-fr][-day][-phone] | P0.30 People | Figma's sample people, Amina picked (same: the two Rayan accounts, the new one picked) | lang day phone
    if let Some(state) = asked.state("#people-", "full") {
        return shown(view! { <crate::screens::people::PeoplePreview state=state /> });
    }
    // address: #verify-{full,sent,wrong,expired,verifying,resent,offline,many,server}[-ar|-fr][-day][-phone] | P0.12 Verify your email | Figma's sample answers; `sent` counts down from 0:42 | lang day phone
    if let Some(state) = asked.state("#verify-", "full") {
        return Some(account::verify_email(state));
    }
    // address: #forgot-{ident,sending,unknown,offline,code,wrong,expired,many,new,short,saving,notsent}[-ar|-fr][-day][-phone] | P0.14 Forgot password | Figma's samples; `code` and `many` count down from 0:42 | lang day phone
    if let Some(state) = asked.state("#forgot-", "ident") {
        return Some(account::forgot_password(state));
    }
    // address: #signin[-ar|-fr][-day][-phone] | P0.15 Sign-in-needed sheet | Open over an empty page (the screen behind comes with P1) | lang day phone
    if asked.state("#signin", "").is_some() {
        return Some(account::sign_in_sheet());
    }
    // address: #login-live | P0.10 Log in | The real form against the Supabase project baked into the build (D-503 without one); the answer is logged to the console | lang day phone
    if asked.0 == "#login-live" {
        return Some(account::log_in_live());
    }
    // address: #login-{full,error,loading,offline,unknown,many,server} | P0.10 Log in | Figma's sample answers; the form works (Enter, Back, links do nothing here) | lang day phone
    if let Some(state) = asked.state("#login-", "full") {
        return Some(account::log_in(state));
    }
    // address: #notfound | P0.03 404 | The cold solder joint page | lang day phone
    // `#notfound-ar-day` (debug builds) opens P0.03; `-phone` lays it out 393 wide.
    if asked.state("#notfound", "").is_some() {
        return shown(view! { <NotFound on_back=Callback::new(|_| ()) /> });
    }
    // address: #alumni | P8.08 Alumni | We're working on it | lang day phone
    if asked.state("#alumni", "").is_some() {
        return shown(view! { <Alumni on_back=Callback::new(|_| ()) /> });
    }
    // address: #launch-{0,150,300,600} | P0.01 Launch | The launch flash frozen at that moment, in ms (any number works) |
    // `#launch-150` (debug builds) holds the launch flash at 150 ms, to compare with
    // the Figma frame of that moment.
    if let Some(ms) = asked
        .0
        .strip_prefix("#launch-")
        .and_then(|m| m.parse::<u32>().ok())
    {
        let held = format!("--held: -{ms}ms");
        return Some(view! { <main id="app" class="held" style=held><Launch on_done=Callback::new(|_| ()) /></main> }.into_any());
    }
    None
}
