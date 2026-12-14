//! P1.10 Manage, the phone's Manage tab (Figma 57:3214; PC has no such screen, the
//! sidebar's Manage group lists the same tools). Only the tools the person's powers
//! open are shown (R15). Coming up and In preparation for you list workshops, so they
//! arrive with them (phase 1); until then Your tools stands alone.

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::SectionHeader;
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::shell::Tool;

#[component]
pub fn Manage(#[prop(into)] tools: Signal<Vec<Tool>>, on_tool: Callback<Tool>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let rows = move || {
        let lang = ui.lang.get();
        tools
            .get()
            .into_iter()
            .map(|tool| {
                view! {
                    <button type="button" class="manage-tool" on:click=move |_| on_tool.run(tool)>
                        <span class="manage-tool-text">
                            <span class="manage-tool-name t-body-strong">{t(lang, tool.label_id(), None)}</span>
                            <span class="manage-tool-line t-label-regular">{t(lang, tool.line_id(), None)}</span>
                        </span>
                        <IconView icon=Icon::Chevron size=20 />
                    </button>
                }
            })
            .collect_view()
    };
    view! {
        <div class="manage">
            <SectionHeader title=Signal::derive(move || t(ui.lang.get(), "manage-your-tools", None)) />
            <div class="manage-tools">{rows}</div>
        </div>
    }
}

/// The debug page `#manage-full`: the app admin's eleven tools (57:3214 lists them).
#[cfg(debug_assertions)]
#[component]
pub fn ManagePreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PhoneShell, TabId, Who};
    let _ = state;
    let nothing = Callback::new(|_| ());
    view! {
        <PhoneShell who=Signal::stored(Who::PowerHolder) selected=RwSignal::new(TabId::Manage)
            inbox=3u32 offline=false on_inbox=nothing on_search=nothing>
            <Manage tools=Signal::stored(Tool::ALL.to_vec()) on_tool=Callback::new(|_| ()) />
        </PhoneShell>
    }
}
