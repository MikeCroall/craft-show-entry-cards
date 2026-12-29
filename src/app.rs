use crate::{
    render::{TypstInputs, render_to_bytes},
    sections::{Section, SectionGroup},
};

use base64::{Engine as _, engine::general_purpose};
use leptos::prelude::*;
use leptos_use_signal_debounce_throttle::signal_debounced;
use std::{collections::HashMap, iter};
use strum::IntoEnumIterator as _;

const DEBOUNCE_MS: f64 = 400.;
const PDF_FILENAME: &str = "prefilled-entry-card.pdf";

fn some_if_not_blank(signal_in: ReadSignal<String>) -> Option<String> {
    Some(signal_in.get()).filter(|s| !s.trim().is_empty())
}

fn sections_iter_to_view(iter: Vec<Section>) -> impl IntoView {
    iter.iter()
        .map(|section| view! { <option value=section.to_string()>{section.to_string()}</option> })
        .collect::<Vec<_>>()
}

fn optgroup_gen(group: SectionGroup, sections: Vec<Section>) -> impl IntoView {
    view! { <optgroup label=group.to_string()>{sections_iter_to_view(sections)}</optgroup> }
}

fn group_gen(group_opt: Option<SectionGroup>, sections: Vec<Section>) -> impl IntoView {
    match group_opt {
        Some(group) => optgroup_gen(group, sections).into_any(),
        None => sections_iter_to_view(sections).into_any(),
    }
}

fn grouped_sections() -> HashMap<Option<SectionGroup>, Vec<Section>> {
    Section::all_sections_with_specials_from_file().fold(HashMap::new(), |mut map, section| {
        map.entry(section.group()).or_default().push(section);
        map
    })
}

fn section_options() -> impl IntoView {
    let mut grouped_sections = grouped_sections();

    view! {
        {SectionGroup::iter()
            .map(Some)
            .chain(iter::once(None))
            .filter_map(|group_opt| {
                grouped_sections.remove(&group_opt).map(|sections| (group_opt, sections))
            })
            .filter(|(_, sections)| !sections.is_empty())
            .map(|(group_opt, sections)| { group_gen(group_opt, sections) })
            .collect_view()}
    }
}

#[component]
pub fn App() -> impl IntoView {
    let (contact_details, set_contact_details) = signal(String::new());
    let (entrants_name, set_entrants_name) = signal(String::new());
    let (entrants_age, set_entrants_age) = signal(String::new());
    let (section, set_section) = signal(Section::None);

    let live_inputs = Memo::new(move |_| TypstInputs {
        title: PDF_FILENAME.to_string(),
        contact_details: some_if_not_blank(contact_details),
        entrants_name: some_if_not_blank(entrants_name),
        entrants_age: some_if_not_blank(entrants_age),
        section: section.get().as_input(),
    });

    let (rendered_inputs, set_rendered_inputs) = signal(live_inputs.get_untracked());
    let render_if_stale = move || {
        let live = live_inputs.get_untracked();
        if rendered_inputs.with_untracked(|rendered| *rendered != live) {
            set_rendered_inputs.set(live);
        }
    };

    let debounced_inputs: Signal<TypstInputs> = signal_debounced(live_inputs, DEBOUNCE_MS);
    Effect::new(move || {
        debounced_inputs.track();
        render_if_stale();
    });

    let pdf_src = Memo::new(move |_| {
        let raw_pdf = render_to_bytes(rendered_inputs.get());
        format!(
            "data:application/pdf;base64,{}",
            general_purpose::STANDARD.encode(&raw_pdf)
        )
    });

    let save_link = NodeRef::<leptos::html::A>::new();

    view! {
        <div id="outer-container">
            <PrivacyBanner />
            <div id="inputs-container">
                <label for="contact-details">"Contact Details"</label>
                <input
                    id="contact-details"
                    type="text"
                    bind:value=(contact_details, set_contact_details)
                />

                <label for="entrant-name">"Entrant's Name"</label>
                <input
                    id="entrant-name"
                    type="text"
                    bind:value=(entrants_name, set_entrants_name)
                />

                <label for="entrant-age">"Entrant's Age"</label>
                <input
                    id="entrant-age"
                    type="number"
                    min=4
                    max=16
                    bind:value=(entrants_age, set_entrants_age)
                />

                <label for="section">"Section"</label>
                <select
                    name="section"
                    id="section"
                    on:change:target=move |ev| {
                        set_section
                            .set(Section::parse_assuming_special_if_no_match(&ev.target().value()));
                        render_if_stale();
                    }
                    prop:value=move || section.get().to_string()
                >
                    {section_options()}
                </select>

                <a
                    href=pdf_src
                    download=PDF_FILENAME
                    target="_blank"
                    node_ref=save_link
                    on:click=move |_| {
                        render_if_stale();
                        if let Some(link) = save_link.get_untracked() {
                            link.set_href(&pdf_src.get_untracked());
                        }
                    }
                >
                    <button type="button">"Save Pre-filled Entry Card PDF"</button>
                </a>
            </div>
            <object
                id="embed-pdf"
                data=pdf_src
                type="application/pdf"
                title="Pre-filled Entry Card Preview"
            >
                // Only shown by browsers that can't display PDFs inline
                <p id="preview-unavailable">
                    "Preview isn't available on this device, but you can still save your PDF."
                </p>
            </object>
        </div>
    }
}

#[component]
fn PrivacyBanner() -> impl IntoView {
    let (show, set_show) = signal(true);

    view! {
        <Show when=move || show.get()>
            <div id="privacy-banner" class:hidden=move || show.get()>
                <div>
                    <span class="emphasize space-after">"Privacy Notice"</span>
                    "This tool does not transmit any data anywhere. All processing to generate the pre-filled pdf happens on your own device, and all data is lost when the page is closed so be sure to save your pre-filled pdf before leaving! This tool is "
                    <a href="https://github.com/MikeCroall/craft-show-entry-cards" target="_blank">
                        "open source"
                    </a>
                    "!"
                </div>
                <button type="button" on:click=move |_| set_show.set(false)>
                    Dismiss
                </button>
            </div>
        </Show>
    }
}
